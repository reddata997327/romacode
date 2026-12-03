//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/compaction.ts`.
//!
//! Session compaction: summarizes the conversation into a structured
//! checkpoint so work continues inside the model's window. This module
//! carries the sizing math (reserve shares, shrink steps, transcript
//! clipping levels, token estimates) and the prompt templates that the
//! summary requests use; the runtime orchestration (background summaries,
//! fiber ownership) stays with the session runtime.
//!
//! Original imports:
//!   import { AI, ai, AIError, type ContentPart, InvalidProviderOutputError, isContextOverflow, type LLMRequest, Message, type ToolEntry, UnknownProviderError, type Usage } from "@romacode/ai/effect"
//!   import type { StreamOptions } from "@romacode/ai/route"
//!   import type { SessionCompactionResult } from "@romacode/plugin/effect/session"
//!   import type { SessionError } from "@romacode/schema/session-error"
//!   import { makeLocationNode } from "@romacode/util/effect/app-node"
//!   import { Cause, Clock, Context, DateTime, Effect, Exit, Fiber, Layer, Result, Scope, Stream } from "effect"
//!   import { Agent } from "../agent.js"
//!   import { Bus } from "../bus.js"
//!   import { Database } from "../database/database.js"
//!   import { aiClient } from "../effect/app-node-platform.js"
//!   import { Flag } from "../flag.js"
//!   import { Job } from "../job.js"
//!   import { Model } from "../model.js"
//!   import { State } from "../state.js"
//!   import { Token } from "../util/token.js"
//!   import { SessionCompactionBackground } from "./compaction-background.js"
//!   import { SessionCompactionSubagents } from "./compaction-subagents.js"
//!   import type { SessionContext } from "./context.js"
//!   import { SessionEvent } from "./event.js"
//!   import { SessionHistory } from "./history.js"
//!   import type { SessionMessage } from "./message.js"
//!   import { SessionModelRequest } from "./model-request.js"
//!   import { SessionRunnerModel } from "./runner/model.js"
//!   import { SessionRunnerRetry } from "./runner/retry.js"
//!   import { toLLMMessages } from "./runner/to-llm-message.js"
//!   import { SessionRecentText } from "./recent-text.js"
//!   import { SessionStore } from "./store.js"
//!   import { contentFilterError, toSessionError } from "./to-session-error.js"
//!   import { SessionUsage } from "./usage.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Compaction settings (TypeScript: `Settings`).
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub auto: bool,
    /// Room kept free below the model's limits before compacting: a share
    /// such as "20%", or tokens. Unset keeps 15%, and at least 16k, free.
    pub buffer: Option<Buffer>,
    /// Tokens of recent conversation kept verbatim beside the summary.
    pub keep: i64,
    /// Summarize in the background as the context nears the threshold, so
    /// automatic compaction can swap it in.
    pub background: bool,
}

/// The buffer setting: a share of the window or a token count
/// (TypeScript: `number | string`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Buffer {
    Tokens(i64),
    Share(f64),
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            auto: true,
            buffer: None,
            keep: KEEP_DEFAULT,
            background: false,
        }
    }
}

/// The default verbatim tail (TypeScript: the `keep` default).
pub const KEEP_DEFAULT: i64 = 20_000;

/// After each "too long" rejection, the next attempt aims at this share of
/// the first rejected request's size (TypeScript: `SHRINK_STEPS`).
pub const SHRINK_STEPS: [f64; 4] = [0.85, 0.7, 0.5, 0.35];

/// The least of the window kept free for the last reply before compaction
/// and for the summary itself (TypeScript: `RESERVE_MIN`).
pub const RESERVE_MIN: i64 = 16_000;

/// Share of the window kept free before automatic compaction. Above
/// `RESERVE_MIN`, the margin between it and `summaryRoom` absorbs a large
/// step past the trigger, so the whole conversation still goes out unchanged
/// and reuses the cache. Single steps grew by up to ~22k tokens at p99 in
/// real sessions (TypeScript: `RESERVE_SHARE`).
pub const RESERVE_SHARE: f64 = 0.15;

/// A common window size, assumed for the compaction request when the model's
/// window is unknown (TypeScript: `UNKNOWN_WINDOW`).
pub const UNKNOWN_WINDOW: i64 = 200_000;

/// A summary gets at least this much output, or the room left if less, even
/// when the estimate margin leaves less (TypeScript: `SUMMARY_OUTPUT_FLOOR`).
pub const SUMMARY_OUTPUT_FLOOR: i64 = 32_000;

/// How far one exchange of a summary transcript is shortened, in the order
/// the levels apply (TypeScript: the level constants).
pub const OUTPUTS_CLIPPED: i32 = 1;
pub const OUTPUTS_REMOVED: i32 = 2;
pub const USER_ONLY: i32 = 3;
pub const OMITTED: i32 = 4;
pub const TRANSCRIPT_LEVELS: [i32; 5] = [0, OUTPUTS_CLIPPED, OUTPUTS_REMOVED, USER_ONLY, OMITTED];

/// Characters kept, from the start and end, of a cut tool input, tool
/// output, or user message (TypeScript: `TRANSCRIPT_CLIP`).
pub const TRANSCRIPT_CLIP: usize = 2_000;

/// Token estimate for one image (TypeScript: `IMAGE_TOKEN_ESTIMATE`).
pub const IMAGE_TOKEN_ESTIMATE: i64 = 1_500;

/// Token estimate for one PDF (TypeScript: `PDF_TOKEN_ESTIMATE`).
pub const PDF_TOKEN_ESTIMATE: i64 = 2_000;

/// Tokens before the ceiling at which a background summary starts
/// (TypeScript: `PRECOMPUTE_LEAD`).
pub const PRECOMPUTE_LEAD: i64 = 60_000;

/// Prompt caches expire this long after their last use unless the model sets
/// `cache.ttl` (TypeScript: `CACHE_LIFETIME`).
pub const CACHE_LIFETIME: i64 = 5 * 60_000;

/// A background summary starts only while this much of the latest response's
/// cache lifetime is left (TypeScript: `CACHE_MARGIN`).
pub const CACHE_MARGIN: i64 = 30_000;

/// The most text a swapped-in summary keeps verbatim beside it, and the tail
/// at which a held summary is replaced, as a share of the budget
/// (TypeScript: `PRECOMPUTED_TAIL_SHARE`).
pub const PRECOMPUTED_TAIL_SHARE: f64 = 0.4;

/// Failed background summaries after which no new one starts until the next
/// compaction (TypeScript: `PRECOMPUTE_MAX_FAILURES`).
pub const PRECOMPUTE_MAX_FAILURES: i32 = 2;

/// The structured summary template every summary must follow
/// (TypeScript: `SUMMARY_TEMPLATE`).
pub const SUMMARY_TEMPLATE: &str = "You MUST use this format for your response (you may omit sections that aren't applicable). Do not include the <template> tags in your response.\n<template>\n## Objective\n- [one or two brief sentences describing what the user is trying to accomplish]\n\n## Requirements\n- [constraints, preferences, requirements, and scope boundaries stated by the user, or \"(none)\"]\n\n## Decisions\n- [decisions already made and why, or \"(none)\"]\n\n## Work State\nBreak the objective into smaller goals and report which are completed, which are being worked on, and which are blocked.\n### Completed\n- [goals that have been completed; otherwise \"(none)\"]\n\n### Active\n- [goals currently being worked on; otherwise \"(none)\"]\n\n### Blocked\n- [anything blocking progress, and why; otherwise \"(none)\"]\n\n## Next Move\n1. [ordered list of next actions, or \"(none)\"]\n\n## Relevant Files\nList the files and directories, other than the current working directory, that another agent would need to open to continue this work. Include at most 15, most important first. Do not list every file that was read or changed. Include paths outside the current working directory when relevant. If none, write \"(none)\".\n- `[file or directory path]`: [brief reason it matters]\n\n## Important Context\n- [facts the next agent cannot continue without and cannot easily find on its own; or \"(none)\"]\n</template>";

/// The summary rules (TypeScript: `SUMMARY_RULES`).
pub const SUMMARY_RULES: &str = "Rules:\n- Keep each section concise. Use terse, single-line bullets, not prose paragraphs or nested lists.\n- Prefer short references over detailed restatement. It is fine to leave out information the next agent can recover from the code or the files listed above.\n- Preserve exact file paths, symbols, commands, error strings, URLs, and identifiers.\n- Carry forward only user questions or requests that remain unanswered or require further action. Do not repeat ones that newer history has answered or resolved. Preserve exact wording when carrying one forward.\n- Preserve consequential workflow state, including whether changes are uncommitted, committed, pushed, under review, or merged.\n- Do not mention the summary process or that context was compacted.";

/// The response nudge when the template was not followed
/// (TypeScript: `NUDGE`).
pub const NUDGE: &str = "The previous response did not fill in the required summary template. Do not call tools. Return the summary as text using the exact section headings from the template.";

/// Summaries written with the previous template carry this catch-all heading
/// (TypeScript: `LEGACY_HEADING`).
pub const LEGACY_HEADING: &str = "## Additional Context";

/// Builds the summary prompt (TypeScript: `buildPrompt`). `jobs`: the
/// `compaction_jobs` flag, under which the checkpoint lists the session's
/// subagents and background jobs itself.
pub fn buildPrompt(update: bool, legacy: bool, jobs: bool) -> String {
    let shared = [
        format!(
            "Summarize only what the user and the assistant said and did. Leave out instructions and setup the assistant was given rather than told by the user: repository conventions, instruction files such as AGENTS.md, and environment details like {}. The next agent receives current versions of all of these separately.",
            if jobs { "this session's ID" } else { "the session ID" }
        ),
        SUMMARY_TEMPLATE.to_string(),
        SUMMARY_RULES.to_string(),
        "Do not continue the task or call tools.".to_string(),
        "Return only the structured summary in the requested format. Do not include a preamble, explanation, or other commentary.".to_string(),
    ];
    if !update {
        return [
            "You MUST summarize the conversation above into a structured summary that will be given to another agent to resume the work.".to_string(),
            shared.join("\n\n"),
        ]
        .join("\n\n");
    }
    let mut parts = vec![
        "Update the existing checkpoint in the conversation above into one consolidated summary.".to_string(),
    ];
    if legacy {
        // Before the checkpoint rewrite, summaries kept nearly everything: every
        // file touched, per-edit changelogs, restated AGENTS.md conventions, and
        // an "Additional Context" section that grew on every update. The
        // preserve-first update prompt would carry that detail forward
        // indefinitely, so a checkpoint from that template is rewritten once at
        // the current level of detail.
        parts.push("The existing checkpoint was written with an earlier format that recorded far more detail than this one asks for. Rewrite it at the level of detail described below rather than carrying its detail forward. Keep its requirements, decisions, and open questions; they came from earlier conversation with the user.".to_string());
    }
    parts.push("Newer history always takes precedence over the existing checkpoint. Preserve previous information unless newer history clearly contradicts, supersedes, resolves, or makes it stale. If something is no longer relevant to continuing the work, you may remove it.".to_string());
    parts.push("Incorporate newer requirements, decisions, progress, and context. Reconcile Work State and Next Move: move completed work out of Active, remove resolved blockers and answered questions, and preserve unresolved or pending work.".to_string());
    parts.push(format!(
        "Return only the updated Markdown sections. Do not reproduce the {} wrapper tags from the previous checkpoint.",
        if jobs {
            "`<conversation-checkpoint>`, `<summary>`, `<recent-context>`, `<subagents>`, or `<background-work>`"
        } else {
            "`<conversation-checkpoint>`, `<summary>`, or `<recent-context>`"
        }
    ));
    parts.push(shared.join("\n\n"));
    parts.join("\n\n")
}

/// A prompt's size: `measured` is what the provider reported at the latest
/// response, `estimated` is the text since (TypeScript: `Estimate`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Estimate {
    pub measured: i64,
    pub estimated: i64,
}

impl Estimate {
    pub fn total(&self) -> i64 {
        self.measured + self.estimated
    }
}

/// Compaction trigger (TypeScript: `Trigger`).
#[derive(Debug, Clone)]
pub enum Trigger {
    /// `overflow`: the provider just rejected this context as too long.
    Automatic { overflow: bool, estimate: Option<Estimate> },
    /// The `/compact` inbox item, whose message shows the outcome.
    Manual { inputID: String },
}

/// Compaction outcome (TypeScript: `Outcome`).
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// Only `auto` skips: the context fits, or automatic compaction is off.
    Skipped,
    Completed,
    Failed { error: String },
}

/// Token estimate over plain text (TypeScript: `Token.estimate`).
pub fn tokenEstimate(text: &str) -> i64 {
    // Roughly four characters per token, matching the util's heuristic.
    (text.chars().count() as i64).div_ceil(4)
}

/// Clips a text to `TRANSCRIPT_CLIP` characters from the start and end
/// (TypeScript: the transcript clipping pass).
pub fn clip(text: &str) -> String {
    let characters: Vec<char> = text.chars().collect();
    if characters.len() <= TRANSCRIPT_CLIP * 2 {
        return text.to_string();
    }
    let head: String = characters[..TRANSCRIPT_CLIP].iter().collect();
    let tail: String = characters[characters.len() - TRANSCRIPT_CLIP..].iter().collect();
    format!("{head}...{tail}")
}

/// Token estimate for one media part by MIME type
/// (TypeScript: `estimateMedia`).
pub fn estimateMedia(mime: &str) -> i64 {
    let kind = mime.to_lowercase();
    if kind.starts_with("image/") {
        IMAGE_TOKEN_ESTIMATE
    } else if kind == "application/pdf" {
        PDF_TOKEN_ESTIMATE
    } else {
        0
    }
}

/// The largest request the model takes while leaving room for its reply:
/// `RESERVE_SHARE` of the window, or `RESERVE_MIN` when that is more. A
/// summary request that must be shrunk is aimed at the same size. A window
/// too small to give up `RESERVE_MIN` keeps `RESERVE_SHARE`
/// (TypeScript: `calculateCeiling`).
pub fn calculateCeiling(limit: &Limit, buffer: Option<&Buffer>) -> f64 {
    let window = inputWindow(limit);
    if window <= 0 {
        return f64::INFINITY;
    }
    let tokens = match buffer {
        Some(Buffer::Share(share)) => ((window as f64 * share) / 100.0).round() as i64,
        Some(Buffer::Tokens(tokens)) => *tokens,
        None => return window as f64 - ((window as f64 * RESERVE_SHARE).floor()).max(if window >= 2 * RESERVE_MIN { RESERVE_MIN } else { 0 }),
    };
    // A buffer that leaves no room, such as one set for a larger model, is
    // ignored.
    if tokens < window {
        return (window - tokens) as f64;
    }
    window as f64
        - ((window as f64 * RESERVE_SHARE).floor())
            .max(if window >= 2 * RESERVE_MIN { RESERVE_MIN } else { 0 }) as f64
}

/// The largest summary request that leaves `RESERVE_MIN` of the window for
/// the summary, or less when the request cannot generate that much. Zero for
/// an unknown window (TypeScript: `summaryRoom`).
pub fn summaryRoom(limit: &Limit, output: i64) -> i64 {
    (inputWindow(limit) - RESERVE_MIN.min(output)).max(0)
}

/// The largest prompt the model takes, or 0 when unknown. Unknown limits are
/// reported as 0, and an unknown input limit falls back to the context
/// window. The context window also holds the reply, so an input limit above
/// it, as some catalogs and config overrides report, cannot be used in full
/// (TypeScript: `inputWindow`).
pub fn inputWindow(limit: &Limit) -> i64 {
    match (limit.input, limit.context) {
        (Some(input), Some(context)) => input.min(context),
        (Some(input), None) => input,
        (None, Some(context)) => context,
        (None, None) => 0,
    }
}

/// Model limits (TypeScript: the context model's `limit`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Limit {
    pub context: Option<i64>,
    pub input: Option<i64>,
    pub output: Option<i64>,
}

/// Token counters on an assistant message
/// (TypeScript: `message.tokens`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tokens {
    pub input: i64,
    pub output: i64,
    pub reasoning: i64,
    pub cache_read: i64,
    pub cache_write: i64,
}

/// The prompt size of a measured message
/// (TypeScript: `promptTokens`).
pub fn promptTokens(tokens: &Tokens) -> i64 {
    tokens.input + tokens.cache_read + tokens.cache_write + tokens.output + tokens.reasoning
}

/// Whether a message's usage can anchor the next estimate: only the current
/// provider's counts are trusted, because another provider's count may
/// describe a native window this model cannot replay
/// (TypeScript: `hasMeasuredPrompt`).
pub fn hasMeasuredPrompt(
    message_is_assistant: bool,
    message_provider: &str,
    model_provider: &str,
    has_error: bool,
    tokens: Option<&Tokens>,
) -> bool {
    message_is_assistant
        && message_provider == model_provider
        && !has_error
        && tokens.map(promptTokens).unwrap_or(0) > 0
}

/// The duration unit table in milliseconds per unit
/// (TypeScript: `DURATION_UNITS`).
pub const DURATION_UNITS: [(&str, i64); 5] = [
    ("ms", 1),
    ("s", 1_000),
    ("m", 60_000),
    ("h", 3_600_000),
    ("d", 86_400_000),
];

/// Parses a duration string into milliseconds (TypeScript: the duration
/// parser using `DURATION_UNITS`).
pub fn parseDuration(text: &str) -> Option<i64> {
    let text = text.trim();
    let split = text
        .find(|character: char| !character.is_ascii_digit())
        .unwrap_or(text.len());
    let (number, unit) = text.split_at(split);
    let value: i64 = number.trim().parse().ok()?;
    let (_, millis) = DURATION_UNITS.iter().find(|(known, _)| *known == unit)?;
    Some(value * millis)
}

/// The newest whole, real user messages within `keep` tokens: no synthetic
/// guidance, no half of an attachment (TypeScript: `recentUserMessages`).
pub fn recentUserMessages<'a>(messages: &[&'a str], keep: i64, estimates: &[i64]) -> Vec<&'a str> {
    let mut total = 0i64;
    let mut kept = 0usize;
    for (index, estimate) in estimates.iter().enumerate().rev() {
        if total + *estimate > keep {
            break;
        }
        total += *estimate;
        kept = index;
    }
    messages[kept..].to_vec()
}

/// The size of the prompt the loaded context sends
/// (TypeScript: `estimatePrompt`). The anchor is the newest assistant
/// message the current provider measured; everything after it is estimated
/// from text.
pub fn estimatePrompt(anchor_tokens: Option<&Tokens>, tail_estimates: &[i64]) -> Estimate {
    match anchor_tokens {
        None => Estimate {
            measured: 0,
            estimated: tail_estimates.iter().sum(),
        },
        Some(tokens) => Estimate {
            measured: tokens.input + tokens.cache_read + tokens.cache_write + tokens.output + tokens.reasoning,
            estimated: tail_estimates.iter().sum(),
        },
    }
}

/// Total prompt size of an estimate (TypeScript: `estimateContext`).
pub fn estimateContext(estimate: &Estimate) -> i64 {
    estimate.total()
}

/// Lowers the output limit to the room the request being sent leaves in the
/// window, so the input and the requested output never exceed the window by
/// our own estimate (TypeScript: `fitOutput`).
pub fn fitOutput(current: i64, limit: &Limit, size: Option<Estimate>) -> i64 {
    let input = size.unwrap_or(Estimate {
        measured: 0,
        estimated: 0,
    });
    let room = inputWindow(limit);
    let limit_for_input = (room - input.total()).max(0);
    let limit_for_total = (room - input.measured).max(0);
    current.min(limit_for_input.max(SUMMARY_OUTPUT_FLOOR.min(limit_for_total)))
}

/// The compaction service state (TypeScript: the layer's closure state).
#[derive(Debug, Clone, Default)]
pub struct ServiceState {
    pub settings: Settings,
    /// Consecutive failures of the last shrink chain.
    pub failures: i32,
}

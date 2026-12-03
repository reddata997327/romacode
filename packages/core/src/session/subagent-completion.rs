//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/subagent-completion.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import { BackgroundResult } from "./background-result.js"
//   import type { Job } from "../job.js"
//   import type { SessionBackground } from "./background.js"
//   import type { SessionMessage } from "./message.js"
//   import type { SessionSchema } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const NO_TEXT: &str = "Subagent completed without a text response.";
pub type RunningBackgroundItem = String /* SessionBackground.OutstandingItem */; // original: type RunningBackgroundItem = SessionBackground.OutstandingItem
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SyntheticSession {
    pub synthetic: String /* (input: { */,
    pub id: Option<String /* SessionMessage.ID */>,
    pub sessionID: String /* SessionSchema.ID */,
    pub text: String,
    pub description: Option<String>,
    pub metadata: Option<String /* SessionSchema.Metadata */>,
}
pub fn text(_message: String /* SessionMessage.Info */) {
    // if (message?.type !== "assistant") return NO_TEXT
    //   return (
    //     message.content
    //       .filter((part) => part.type === "text")
    //       .map((part) => part.text)
    //       .filter((text) => text.length > 0)
    //       .join("\n\n") || NO_TEXT
    //   )
}
pub const clean_SOURCE: &str = r#"(value: string) => value.replace(/\s+/g, " ").trim()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const truncate_SOURCE: &str = r#"(value: string, max: number) => {
  const chars = Array.from(value)
  return chars.length <= max ? value : `${chars.slice(0, max - 1).join("")}…`
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns string).
pub fn formatBody(_body: String, _childSessionID: String /* SessionSchema.ID */, _background: String /* ReadonlyArray<RunningBackgroundItem> */) {
    // if (!background || background.length === 0) return body
    //   return `${body}${STILL_RUNNING}${background.map((item) => line(item, childSessionID)).join("\n")}`
}
pub fn line(_item: RunningBackgroundItem, _owner: String /* SessionSchema.ID */) {
    // const location = item.sessionID !== owner ? `, in ${item.sessionID}` : ""
    //   if (item.kind === "codemode") return `- Code Mode script (${item.jobID}${location})`
    //   if (item.kind === "shell") return `- shell (${item.shellID}${location}): ${clean(item.command)}`
    //   if (item.kind === "image") return `- image (${item.model}${location}): ${item.path}`
    //   if (item.kind === "video") return `- video (${item.path}${location})`
    //   return `- subagent (${item.agent}, sessionID: ${item.childSessionID}): ${clean(item.description)}`
}
pub const deliver_SOURCE: &str = r#"Effect.fnUntraced(function* <E>(
  sessions: SyntheticSession<E>,
  jobs: Pick<Job.Interface, "completeBackground">,
  input: Pick<Job.Info, "status" | "output" | "error" | "notificationID"> & {
    recovery: Extract<Job.Recovery, { kind: "subagent" }>
  },
) {
  if (input.status === "running") return
  const recovery = input.recovery
  const body =
    input.status === "completed"
      ? (input.output ?? NO_TEXT)
      : input.status === "error"
        ? (input.error ?? "Subagent failed")
        : (input.output ?? input.error ?? "Subagent cancelled")
  // Older rows lack the snapshot. Replay their recorded job status and preserve the full report body.
  const state = input.status === "completed" && recovery.outstanding?.length ? "running" : input.status
  const formatted = formatBody(body, recovery.childSessionID, recovery.outstanding)
  yield* sessions.synthetic({
    ...(input.notificationID ? { id: input.notificationID } : {}),
    sessionID: recovery.parentSessionID,
    description: recovery.description,
    text: BackgroundResult.render(
      `kind="subagent" sessionID="${recovery.childSessionID}" state="${state}" description="${recovery.description}"`,
      formatted,
    ),
    metadata: { source: "subagent", childID: recovery.childSessionID, agent: recovery.agent, state: input.status },
  })
  if (input.notificationID) yield* jobs.completeBackground(input.notificationID, recovery.parentSessionID)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** A Session handle narrow enough for both Session.Service and SessionExecution to deliver a report. */




/** `value` on one line, with runs of whitespace collapsed. */
/** `value` cut to at most `max` characters, ending with an ellipsis when cut, never splitting a surrogate pair. */
const STILL_RUNNING = "\n\nBackground work still running:\n"



/** One running background item as a list line, naming the session it runs in when that is not `owner`. */"#;

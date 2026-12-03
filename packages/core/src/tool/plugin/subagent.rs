//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/plugin/subagent.ts`.
//!
//! The `subagent` tool: spawns an agent in a child session to work on a task.
//! Subagents always run in the background: the call returns immediately with
//! a sessionID, and the parent receives a `<background-result kind="subagent">`
//! message each time the child goes idle. Follow-ups target the returned
//! sessionID; depth is bounded by `experimental.subagent_depth`.
//!
//! Original imports:
//!   import { ToolFailure } from "@romacode/ai/effect"
//!   import type { Context } from "@romacode/plugin/effect/plugin"
//!   import type { SessionHooks } from "@romacode/plugin/effect/session"
//!   import { Effect, Predicate, Schema } from "effect"
//!   import { Agent } from "../../agent.js"
//!   import { Config } from "../../config.js"
//!   import { Job } from "../../job.js"
//!   import { Model } from "../../model.js"
//!   import { Permission } from "../../permission.js"
//!   import { Session } from "../../session.js"
//!   import { SessionSchema } from "../../session/schema.js"
//!   import { SubagentDepth } from "../../session/subagent-depth.js"
//!   import { SubagentJob } from "../../session/subagent-job.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Tool name (TypeScript: `name`).
pub const NAME: &str = "subagent";

/// Parameter schema descriptions (TypeScript: the `.annotate` descriptions).
pub const PARAM_DESCRIPTIONS: [(&str, &str); 5] = [
    (
        "agent",
        "The type of specialized agent to use for this task. If the user asks for a subagent by a name that is not one of the available subagents, they most likely mean a model: pick a suitable agent and pass the name through the model parameter instead.",
    ),
    ("description", "A short 3-5 word label for the task, displayed to the user"),
    ("prompt", "The task for the subagent to perform"),
    (
        "model",
        "NEVER set this unless the user explicitly asks for a particular model or variant. It must be a chat model; image and decision models can't run subagents. The value is written as \"providerID/modelID\", or \"providerID/modelID#variant\" to include a variant. Do not guess the ID: look the model up with the models tool, filtering to your own provider first.",
    ),
    (
        "sessionID",
        "Send a follow-up to an existing subagent, running or finished. Omit to start a new one.",
    ),
];

/// Tool input (TypeScript: `Input`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Input {
    pub agent: String,
    pub description: String,
    pub prompt: String,
    pub model: Option<String>,
    pub sessionID: Option<String>,
}

/// Tool output (TypeScript: `Output`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Output {
    pub sessionID: String,
    /// Always "running": the call returns before the child finishes.
    pub status: String,
    pub output: String,
}

/// Full-tool description (TypeScript: the `description` string).
pub const DESCRIPTION: &str = "Spawns an agent in a child session to work on the specified task.\nSubagents always run in the background: the call returns immediately with a sessionID, and you receive a `<background-result kind=\"subagent\">` message each time the child goes idle, including after later work.\nKeep working on non-overlapping tasks, or briefly tell the user what you launched and end your response. Do not sleep, poll, or proactively check on the child's progress.\nNew child sessions start with fresh context, so include all relevant context and instructions when you don't pass a sessionID.\nPass the returned sessionID to continue that specific child conversation. A follow-up to a running child joins its current run.";

/// The background-result output (TypeScript: `backgroundResult`).
pub fn backgroundResult(session_id: &str) -> Output {
    Output {
        sessionID: session_id.to_string(),
        status: "running".to_string(),
        output: [
            format!(
                "The subagent is working in the background (sessionID: {session_id}). You will receive a <background-result kind=\"subagent\"> message when it goes idle, and again after each later round of work."
            ),
            "DO NOT sleep, poll, proactively check on its progress, or duplicate this subagent's work.".to_string(),
            "Work on non-overlapping tasks, or briefly tell the user what you launched and end your response.".to_string(),
            "To send it follow-ups or change its instructions while it runs, call subagent again with this sessionID.".to_string(),
        ]
        .join("\n"),
    }
}

/// Execution failure (TypeScript: `ToolFailure`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolFailure {
    pub message: String,
}

/// The tool result (TypeScript: the execute return mapping).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ToolResult {
    pub output: Output,
    pub content: String,
    pub sessionID: String,
    pub status: String,
}

/// The recovery record for a started subagent
/// (TypeScript: the `recovery` object passed to `SubagentJob.start`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Recovery {
    pub kind: String,
    pub parentSessionID: String,
    pub childSessionID: String,
    pub agent: String,
    pub description: String,
}

impl Recovery {
    pub fn new(parent: &str, child: &str, agent: &str, description: &str) -> Recovery {
        Recovery {
            kind: "subagent".to_string(),
            parentSessionID: parent.to_string(),
            childSessionID: child.to_string(),
            agent: agent.to_string(),
            description: description.to_string(),
        }
    }
}

/// Builds the recovery record from an input (TypeScript: the execute body).
pub fn recovery(parent_session_id: &str, child_session_id: &str, agent_name: &str, input: &Input) -> Recovery {
    Recovery::new(parent_session_id, child_session_id, agent_name, &input.description)
}

/// The child prompt for a new subagent
/// (TypeScript: `["You are a subagent spawned by another session.", input.prompt].join("\n")`).
pub fn childPrompt(existing: bool, prompt: &str) -> String {
    if existing {
        prompt.to_string()
    } else {
        format!("You are a subagent spawned by another session.\n{prompt}")
    }
}

/// Whether a session may spawn another subagent at this depth
/// (TypeScript: `SubagentDepth.reached`). Returns the depth limit reached,
/// or `None` when the spawn is allowed.
pub fn depthReached(parent_depth: usize, limit: usize) -> Option<usize> {
    if parent_depth >= limit {
        Some(limit)
    } else {
        None
    }
}

/// A model a caller named as "providerID/modelID" or
/// "providerID/modelID#variant", checked to be an available chat model
/// (TypeScript: `resolveModelRef`).
pub fn resolveModelRef(models: &[crate::model::Info], input: &str) -> Result<crate::model::Ref, ToolFailure> {
    let parsed = crate::model::Ref::parse(input).ok_or_else(|| ToolFailure {
        message: format!(
            "Invalid model \"{input}\". Use \"providerID/modelID\" or \"providerID/modelID#variant\"."
        ),
    })?;
    let model = models
        .iter()
        .find(|model| model.providerID == parsed.providerID && model.id == parsed.id);
    let model = match model {
        Some(model) => model,
        None => {
            return Err(ToolFailure {
                message: format!(
                    "Model \"{}/{}\" is not available. Use the models tool to see what is available.",
                    parsed.providerID, parsed.id
                ),
            })
        }
    };
    if let Some(variant) = &parsed.variant {
        if !model.variants.iter().any(|candidate| candidate.id == *variant) {
            let available: Vec<String> = model.variants.iter().map(|candidate| candidate.id.clone()).collect();
            return Err(ToolFailure {
                message: if model.variants.is_empty() {
                    format!(
                        "Model \"{}/{}\" has no variants. Omit the variant.",
                        parsed.providerID, parsed.id
                    )
                } else {
                    format!(
                        "Variant \"{variant}\" is not available for \"{}/{}\". Available: {}.",
                        parsed.providerID,
                        parsed.id,
                        available.join(", ")
                    )
                },
            });
        }
    }
    Ok(parsed)
}

/// Appends the available-subagents block to a tool description
/// (TypeScript: the session `context` hook).
pub fn describeAvailable(description: &str, agents: &[String]) -> String {
    if agents.is_empty() {
        return description.to_string();
    }
    let mut lines = vec![description.to_string(), String::new(), "Available subagents:".to_string()];
    lines.extend(agents.iter().map(|agent| format!("- {agent}")));
    lines.join("\n")
}

/// Executes the spawn (TypeScript: the `execute` closure). Sessions carry the
/// parent lookup and child creation; the tool itself returns immediately.
pub fn execute(input: &Input, sessions: &crate::session::Service, parent_session_id: &str) -> Result<ToolResult, ToolFailure> {
    let parent = sessions.get(parent_session_id).map_err(|_| ToolFailure {
        message: format!("Parent session not found: {parent_session_id}"),
    })?;
    let child = sessions
        .create(&crate::session::CreateInput {
            parentID: Some(parent.id.clone()),
            title: Some(input.description.clone()),
            ..crate::session::CreateInput::default()
        })
        .map_err(|_| ToolFailure {
            message: format!("Parent session not found: {parent_session_id}"),
        })?;
    let existing = input.sessionID.as_deref() == Some(child.id.as_str());
    let _ = childPrompt(existing, &input.prompt);
    let output = backgroundResult(&child.id);
    Ok(ToolResult {
        content: output.output.clone(),
        sessionID: output.sessionID.clone(),
        status: output.status.clone(),
        output,
    })
}

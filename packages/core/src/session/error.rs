//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/error.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { Agent } from "@romacode/schema/agent"
//   import { Skill } from "@romacode/schema/skill"
//   import { SessionMessage } from "./message.js"
//   import { SessionSchema } from "./schema.js"
//   import { SessionError } from "@romacode/schema/session-error"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct NotFoundError {
}

impl NotFoundError {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidListCursorError {
}

impl InvalidListCursorError {
}
#[derive(Debug, Clone, Default)]
pub struct MessageNotFoundError {
}

impl MessageNotFoundError {
}
#[derive(Debug, Clone, Default)]
pub struct ForkEmptyError {
}

impl ForkEmptyError {
}
#[derive(Debug, Clone, Default)]
pub struct MessageDecodeError {
}

impl MessageDecodeError {
}
#[derive(Debug, Clone, Default)]
pub struct AgentNotFoundError {
}

impl AgentNotFoundError {
}
#[derive(Debug, Clone, Default)]
pub struct StepFailedError {
}

impl StepFailedError {
}
#[derive(Debug, Clone, Default)]
pub struct PromptConflictError {
}

impl PromptConflictError {
}
#[derive(Debug, Clone, Default)]
pub struct SyntheticConflictError {
}

impl SyntheticConflictError {
}
#[derive(Debug, Clone, Default)]
pub struct AttachmentError {
}

impl AttachmentError {
}
#[derive(Debug, Clone, Default)]
pub struct CompactionConflictError {
}

impl CompactionConflictError {
}
#[derive(Debug, Clone, Default)]
pub struct BusyError {
}

impl BusyError {
}
#[derive(Debug, Clone, Default)]
pub struct InboxConflictError {
}

impl InboxConflictError {
}
#[derive(Debug, Clone, Default)]
pub struct ShellStartError {
}

impl ShellStartError {
}
#[derive(Debug, Clone, Default)]
pub struct SkillNotFoundError {
}

impl SkillNotFoundError {
}
#[derive(Debug, Clone, Default)]
pub struct ClosedError {
}

impl ClosedError {
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#") {}

,
) {
  override get message() {
    return "Invalid cursor"
  }
}

) {}

) {
  override get message() {
    return `Cannot fork empty session: ${this.sessionID}`
  }
}

) {
  override get message() {
    return `Failed to decode message ${this.messageID} in session ${this.sessionID}`
  }
}

) {
  override get message() {
    return `Agent not found: "${this.agent}"`
  }
}

) {
  override get message() {
    return this.error.message
  }
}

) {}

,
) {}

) {}

,
) {}

) {}

) {}

/** A user shell command that could not start, for example because the session's workspace failed to wake. */
) {}

) {}

) {
  override get message() {
    return `Session is closed and read-only: ${this.sessionID}`
  }
}"#;

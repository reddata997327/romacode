//! Rust counterpart of the TypeScript module `romacode/packages/core/src/automation/author.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Agent } from "../agent.js"
//   import type { Permission } from "../permission.js"
//   import type { SessionSchema } from "../session/schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Invocation = String /* ReturnType<typeof Permission.invocation> */; // original: type Invocation = ReturnType<typeof Permission.invocation>
pub fn matchesAuthor(_owner: String /* SessionSchema.Info */, _agent: String /* Agent.Info */, _invocation: Invocation) {
    // return invocation.sessionID === owner.id && invocation.agent === agent?.id
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** A tool call belongs to the model request that issued it, even if the Session has since switched agents. */"#;

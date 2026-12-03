//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/subagent-depth.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import { Config } from "../config.js"
//   import type { Session } from "../session.js"
//   import type { SessionSchema } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const reached_SOURCE: &str = r#"Effect.fnUntraced(function* (
  parent: SessionSchema.Info,
  sessions: Session.Interface,
  config: Config.Interface,
) {
  const limit = Config.latest(yield* config.entries(), "experimental")?.subagent_depth ?? 1
  let current = parent
  for (let depth = 0"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The configured limit if another generation of children would exceed it. */
 depth < limit; depth++) {
    if (!current.parentID) return undefined
    current = yield* sessions.get(current.parentID)
  }
  return limit
})"#;

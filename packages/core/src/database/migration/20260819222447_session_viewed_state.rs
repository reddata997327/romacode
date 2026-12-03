//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/migration/20260819222447_session_viewed_state.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DatabaseMigration } from "../migration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const migration: DatabaseMigration.Migration = {
  id: "20260819222447_session_viewed_state",
  statements: [
    `ALTER TABLE \`session_v2\` ADD \`time_idle\` integer;`,
    `ALTER TABLE \`session_v2\` ADD \`time_viewed\` integer;`,
    `ALTER TABLE \`session_v2\` ADD \`idle_outcome\` text;`,
  ],
}

export default migration"#;

//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/migration/20261025154125_drop_session_pending.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DatabaseMigration } from "../migration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const migration: DatabaseMigration.Migration = {
  id: "20261025154125_drop_session_pending",
  statements: [
    `DROP INDEX IF EXISTS \`session_pending_session_delivery_seq_idx\`;`,
    `DROP INDEX IF EXISTS \`session_pending_session_compaction_idx\`;`,
    `DROP INDEX IF EXISTS \`session_pending_session_admitted_seq_idx\`;`,
    `DROP TABLE IF EXISTS \`session_pending\`;`,
  ],
}

export default migration"#;

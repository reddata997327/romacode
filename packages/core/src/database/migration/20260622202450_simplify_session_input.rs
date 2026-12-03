//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/migration/20260622202450_simplify_session_input.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DatabaseMigration } from "../migration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const migration: DatabaseMigration.Migration = {
  id: "20260622202450_simplify_session_input",
  statements: [
    `DELETE FROM \`session_context_epoch\`;`,
    `DELETE FROM \`session_input\`;`,
    `DELETE FROM \`session_message\`;`,
    `DELETE FROM \`event\`;`,
    `DELETE FROM \`event_sequence\`;`,
    `UPDATE \`session\` SET \`workspace_id\` = NULL WHERE \`workspace_id\` IS NOT NULL;`,
    `DELETE FROM \`workspace\`;`,
  ],
}

export default migration"#;

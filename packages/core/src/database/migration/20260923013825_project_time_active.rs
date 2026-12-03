//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/migration/20260923013825_project_time_active.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DatabaseMigration } from "../migration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const migration: DatabaseMigration.Migration = {
  id: "20260923013825_project_time_active",
  statements: [
    `ALTER TABLE \`project\` ADD \`time_active\` integer DEFAULT 0 NOT NULL;`,
    `UPDATE \`project\` SET \`time_active\` = \`time_updated\`;`,
  ],
}

export default migration"#;

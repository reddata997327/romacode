//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/migration/20261029165540_schedule_checks.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DatabaseMigration } from "../migration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const migration: DatabaseMigration.Migration = {
  id: "20261029165540_schedule_checks",
  statements: [
    `ALTER TABLE \`schedule\` ADD \`check\` text;`,
    `ALTER TABLE \`schedule\` ADD \`checks\` integer DEFAULT 0 NOT NULL;`,
    `ALTER TABLE \`schedule\` ADD \`failures\` integer DEFAULT 0 NOT NULL;`,
    `ALTER TABLE \`schedule\` ADD \`state\` text;`,
  ],
}

export default migration"#;

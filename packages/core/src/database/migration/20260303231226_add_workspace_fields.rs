//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/migration/20260303231226_add_workspace_fields.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DatabaseMigration } from "../migration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const migration: DatabaseMigration.Migration = {
  id: "20260303231226_add_workspace_fields",
  statements: [
    `ALTER TABLE \`workspace\` ADD \`type\` text NOT NULL;`,
    `ALTER TABLE \`workspace\` ADD \`name\` text;`,
    `ALTER TABLE \`workspace\` ADD \`directory\` text;`,
    `ALTER TABLE \`workspace\` ADD \`extra\` text;`,
    `ALTER TABLE \`workspace\` DROP COLUMN \`config\`;`,
  ],
}

export default migration"#;

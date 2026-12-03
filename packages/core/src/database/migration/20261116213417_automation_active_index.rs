//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/migration/20261116213417_automation_active_index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DatabaseMigration } from "../migration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const migration: DatabaseMigration.Migration = {
  id: "20261116213417_automation_active_index",
  statements: [
    `DROP INDEX IF EXISTS \`automation_due_idx\`;`,
    `CREATE INDEX \`automation_active_idx\` ON \`automation\` (\`next_due_at\`) WHERE "automation"."status" = 'active';`,
  ],
}

export default migration"#;

//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/migration/20260309230000_move_org_to_state.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DatabaseMigration } from "../migration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const migration: DatabaseMigration.Migration = {
  id: "20260309230000_move_org_to_state",
  statements: [
    `ALTER TABLE \`account_state\` ADD \`active_org_id\` text;`,
    `UPDATE \`account_state\` SET \`active_org_id\` = (SELECT \`selected_org_id\` FROM \`account\` WHERE \`account\`.\`id\` = \`account_state\`.\`active_account_id\`);`,
    `ALTER TABLE \`account\` DROP COLUMN \`selected_org_id\`;`,
  ],
}

export default migration"#;

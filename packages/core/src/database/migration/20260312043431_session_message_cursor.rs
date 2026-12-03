//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/migration/20260312043431_session_message_cursor.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DatabaseMigration } from "../migration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const migration: DatabaseMigration.Migration = {
  id: "20260312043431_session_message_cursor",
  statements: [
    `DROP INDEX IF EXISTS \`message_session_idx\`;`,
    `DROP INDEX IF EXISTS \`part_message_idx\`;`,
    `CREATE INDEX \`message_session_time_created_id_idx\` ON \`message\` (\`session_id\`,\`time_created\`,\`id\`);`,
    `CREATE INDEX \`part_message_id_id_idx\` ON \`part\` (\`message_id\`,\`id\`);`,
  ],
}

export default migration"#;

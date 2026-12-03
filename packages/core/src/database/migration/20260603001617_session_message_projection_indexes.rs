//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/migration/20260603001617_session_message_projection_indexes.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DatabaseMigration } from "../migration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const migration: DatabaseMigration.Migration = {
  id: "20260603001617_session_message_projection_indexes",
  statements: [
    `DROP INDEX IF EXISTS \`session_message_session_idx\`;`,
    `DROP INDEX IF EXISTS \`session_message_session_type_idx\`;`,
    `CREATE INDEX \`event_aggregate_seq_idx\` ON \`event\` (\`aggregate_id\`,\`seq\`);`,
    `CREATE INDEX \`session_message_session_time_created_id_idx\` ON \`session_message\` (\`session_id\`,\`time_created\`,\`id\`);`,
    `CREATE INDEX \`session_message_session_type_time_created_id_idx\` ON \`session_message\` (\`session_id\`,\`type\`,\`time_created\`,\`id\`);`,
  ],
}

export default migration"#;

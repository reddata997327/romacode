//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/migration/20260603160727_jittery_ezekiel_stane.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DatabaseMigration } from "../migration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const migration: DatabaseMigration.Migration = {
  id: "20260603160727_jittery_ezekiel_stane",
  statements: [
    `DROP INDEX IF EXISTS \`session_input_session_pending_seq_idx\`;`,
    `CREATE INDEX IF NOT EXISTS \`event_aggregate_type_seq_idx\` ON \`event\` (\`aggregate_id\`,\`type\`,\`seq\`);`,
    `CREATE INDEX IF NOT EXISTS \`session_input_session_pending_delivery_seq_idx\` ON \`session_input\` (\`session_id\`,\`promoted_seq\`,\`delivery\`,\`seq\`);`,
    `CREATE INDEX IF NOT EXISTS \`session_message_session_time_created_id_idx\` ON \`session_message\` (\`session_id\`,\`time_created\`,\`id\`);`,
  ],
}

export default migration"#;

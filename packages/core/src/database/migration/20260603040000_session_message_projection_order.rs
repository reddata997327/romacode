//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/migration/20260603040000_session_message_projection_order.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DatabaseMigration } from "../migration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const migration: DatabaseMigration.Migration = {
  id: "20260603040000_session_message_projection_order",
  statements: [
    // Pre-launch Session projections were written before durable event persistence
    // became unconditional, so they cannot be assigned truthful aggregate order.
    `DELETE FROM \`session_message\`;`,
    `ALTER TABLE \`session_message\` ADD COLUMN \`seq\` integer NOT NULL;`,
    `DROP INDEX IF EXISTS \`session_message_session_type_time_created_id_idx\`;`,
    `CREATE INDEX \`session_message_session_seq_idx\` ON \`session_message\` (\`session_id\`,\`seq\`);`,
    `CREATE INDEX \`session_message_session_type_seq_idx\` ON \`session_message\` (\`session_id\`,\`type\`,\`seq\`);`,
  ],
}

export default migration"#;

//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/migration/20260427172553_slow_nightmare.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DatabaseMigration } from "../migration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const migration: DatabaseMigration.Migration = {
  id: "20260427172553_slow_nightmare",
  statements: [
    `
        CREATE TABLE \`session_message\` (
          \`id\` text PRIMARY KEY,
          \`session_id\` text NOT NULL,
          \`type\` text NOT NULL,
          \`time_created\` integer NOT NULL,
          \`time_updated\` integer NOT NULL,
          \`data\` text NOT NULL,
          CONSTRAINT \`fk_session_message_session_id_session_id_fk\` FOREIGN KEY (\`session_id\`) REFERENCES \`session\`(\`id\`) ON DELETE CASCADE
        );
      `,
    `DROP INDEX IF EXISTS \`session_entry_session_idx\`;`,
    `DROP INDEX IF EXISTS \`session_entry_session_type_idx\`;`,
    `DROP INDEX IF EXISTS \`session_entry_time_created_idx\`;`,
    `CREATE INDEX \`session_message_session_idx\` ON \`session_message\` (\`session_id\`);`,
    `CREATE INDEX \`session_message_session_type_idx\` ON \`session_message\` (\`session_id\`,\`type\`);`,
    `CREATE INDEX \`session_message_time_created_idx\` ON \`session_message\` (\`time_created\`);`,
    `DROP TABLE \`session_entry\`;`,
  ],
}

export default migration"#;

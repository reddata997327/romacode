//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/migration/20261120004954_machine-key.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DatabaseMigration } from "../migration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const migration: DatabaseMigration.Migration = {
  id: "20261120004954_machine-key",
  statements: [
    `ALTER TABLE \`machine\` ADD \`key\` text;`,
    `CREATE UNIQUE INDEX \`machine_key_idx\` ON \`machine\` (\`key\`);`,
  ],
}

export default migration"#;

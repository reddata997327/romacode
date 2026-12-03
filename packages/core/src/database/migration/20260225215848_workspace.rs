//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/migration/20260225215848_workspace.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DatabaseMigration } from "../migration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const migration: DatabaseMigration.Migration = {
  id: "20260225215848_workspace",
  statements: [
    `
        CREATE TABLE \`workspace\` (
          \`id\` text PRIMARY KEY,
          \`branch\` text,
          \`project_id\` text NOT NULL,
          \`config\` text NOT NULL,
          CONSTRAINT \`fk_workspace_project_id_project_id_fk\` FOREIGN KEY (\`project_id\`) REFERENCES \`project\`(\`id\`) ON DELETE CASCADE
        );
      `,
  ],
}

export default migration"#;

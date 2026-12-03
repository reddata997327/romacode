//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/migration/20260812213948_worktree.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DatabaseMigration } from "../migration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const migration: DatabaseMigration.Migration = {
  id: "20260812213948_worktree",
  statements: [
    `
        CREATE TABLE \`worktree\` (
          \`project_id\` text NOT NULL,
          \`directory\` text NOT NULL,
          \`strategy\` text,
          \`time_created\` integer NOT NULL,
          CONSTRAINT \`worktree_pk\` PRIMARY KEY(\`project_id\`, \`directory\`),
          CONSTRAINT \`fk_worktree_project_id_project_id_fk\` FOREIGN KEY (\`project_id\`) REFERENCES \`project\`(\`id\`) ON DELETE CASCADE
        );
      `,
    `
        INSERT INTO \`worktree\` (\`project_id\`, \`directory\`, \`strategy\`, \`time_created\`)
        SELECT
          \`project_id\`,
          \`directory\`,
          CASE
            WHEN \`strategy\` = 'git_worktree' THEN 'git'
            WHEN \`strategy\` IS NOT NULL THEN \`strategy\`
            WHEN \`type\` = 'git_worktree' THEN 'git'
          END,
          \`time_created\`
        FROM \`project_directory\`;
      `,
  ],
}

export default migration"#;

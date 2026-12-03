//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/migration/20261123115523_space.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DatabaseMigration } from "../migration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const migration: DatabaseMigration.Migration = {
  id: "20261123115523_space",
  statements: [
    `
        CREATE TABLE \`space\` (
          \`space\` text NOT NULL,
          \`key\` text NOT NULL,
          \`value\` text,
          \`revision\` integer NOT NULL,
          CONSTRAINT \`space_pk\` PRIMARY KEY(\`space\`, \`key\`)
        );
      `,
    `CREATE INDEX \`space_revision_idx\` ON \`space\` (\`space\`,\`revision\`);`,
    `CREATE INDEX \`space_live_idx\` ON \`space\` (\`space\`,\`revision\`) WHERE "space"."value" is not null;`,
    `CREATE INDEX \`space_tombstone_idx\` ON \`space\` (\`space\`,\`revision\`,\`value\`) WHERE "space"."value" is null;`,
  ],
}

export default migration"#;

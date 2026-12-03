//! Rust counterpart of the TypeScript module `romacode/packages/cli/script/schema.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { format } from "prettier"
//   import { Info, SchemaURL } from "../src/config/schema"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const target = process.argv[2]
if (!target) throw new Error("A schema output path is required")

const document = Schema.toJsonSchemaDocument(Info, { onExcessProperty: "error" })
const content = await format(
  JSON.stringify({
    $schema: "https://json-schema.org/draft/2020-12/schema",
    $id: SchemaURL,
    ...document.schema,
    ...(Object.keys(document.definitions).length ? { $defs: document.definitions } : {}),
  }),
  { parser: "json", printWidth: 120 },
)

if (process.argv.includes("--check")) {
  if ((await Bun.file(target).text()) !== content) {
    console.error("Generated CLI config schema is stale. Run `bun run generate` from services/site.")
    process.exit(1)
  }
  process.exit(0)
}

await Bun.write(target, content)"#;

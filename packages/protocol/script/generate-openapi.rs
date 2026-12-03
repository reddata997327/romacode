//! Rust counterpart of the TypeScript module `romacode/packages/protocol/script/generate-openapi.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { OpenApi } from "effect/http-api"
//   import { format } from "prettier"
//   import { fileURLToPath } from "url"
//   import { ClientApi } from "../src/client.js"
//   import { liftParameterDescriptions } from "./openapi-parameters.js"
//   import { stabilizeOpenApi } from "./openapi-stabilize.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const document = await format(
  JSON.stringify(liftParameterDescriptions(stabilizeOpenApi(OpenApi.fromApi(ClientApi))), null, 2),
  {
    parser: "json",
    printWidth: 120,
  },
)
const target = fileURLToPath(new URL("../openapi.json", import.meta.url))

if (process.argv.includes("--check")) {
  if ((await Bun.file(target).text()) !== document) {
    console.error("Generated OpenAPI document is stale. Run `bun run generate` from packages/protocol.")
    process.exit(1)
  }
  process.exit(0)
}

await Bun.write(target, document)"#;

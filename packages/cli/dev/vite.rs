//! Rust counterpart of the TypeScript module `romacode/packages/cli/dev/vite.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { plugin } from "bun"
//   import { ensureSolidTransformPlugin } from "@opentui/solid/bun-plugin"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"ensureSolidTransformPlugin()
if (process.argv[2] !== "serve") {
  // Vite must initialize before the CLI installs its process/error handling on Bun.
  const { run } = await import("./tui")
  plugin({
    name: "vite-tui-entry",
    setup(build) {
      build.module("@romacode/tui", () => ({ loader: "object", exports: { run } }))
    },
  })
}
await import("../src/index")"#;

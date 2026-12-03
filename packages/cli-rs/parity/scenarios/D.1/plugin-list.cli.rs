//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/D.1/plugin-list.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { env } from "./ts"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `plugin list --builtin` against a fake server: the server's plugins as a table, read by the delegated TS CLI
// through the `--server` argument it was given.


const location = { directory: "/work", project: { id: "proj_test", directory: "/work", canonical: "/work" } }
const features = { server: true }
const state = { status: "active" }

export default defineCli({
  args: ["plugin", "list", "--builtin"],
  env,
  server: {
    routes: [
      {
        path: "/api/plugin",
        json: {
          location,
          data: [
            { id: "romacode.core", source: { type: "builtin" }, features, state },
            { id: "acme", source: { type: "package", target: "acme-plugin", version: "1.2.0" }, features, state },
            { id: "mine", source: { type: "local", path: "/work/plugins/mine" }, features, state },
          ],
        },
      },
    ],
  },
})"#;

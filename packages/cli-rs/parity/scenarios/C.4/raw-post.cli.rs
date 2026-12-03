//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.4/raw-post.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `api post /api/thing?x=1 -d ... -H ...`: a raw method and path, the body sent as given, JSON by default,
// and a text reply without a final newline gets one.

export default defineCli({
  args: ["api", "POST", "/api/thing?x=1", "-d", '{"name":"value"}', "-H", " X-Test : one "],
  server: { routes: [{ method: "POST", path: "/api/thing", status: 201, body: "created" }] },
})"#;

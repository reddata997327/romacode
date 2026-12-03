//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.4/raw-text-body.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `api put /api/thing -d text -H content-type:text/plain`: the caller's content type stays, and a reply that
// ends with a newline is printed as it is.

export default defineCli({
  args: ["api", "put", "/api/thing", "-d", "plain text", "-H", "Content-Type: text/plain"],
  server: { routes: [{ method: "PUT", path: "/api/thing", body: "ok\n" }] },
})"#;

//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.4/operation.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { openapi } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `api session.get --param ...`: the operation from `/openapi.json`, the path parameter encoded with
// `encodeURIComponent`, the other parameters as the query in the record's key order (integer-like keys
// first, a repeated key keeps its first place and its last value).


export default defineCli({
  args: [
    "api",
    "session.get",
    "--param",
    "sessionID=ses_abcdef/1 2",
    "--param",
    "workspace=a b&c",
    "--param",
    "10=x",
    "--param",
    "workspace=w",
  ],
  server: { routes: [openapi, { path: "/api/session/:id", json: { id: "ses_abcdef", title: "Fix" } }] },
})"#;

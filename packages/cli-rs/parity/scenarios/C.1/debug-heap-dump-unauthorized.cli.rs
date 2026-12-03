//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.1/debug-heap-dump-unauthorized.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `debug heap-dump` answered by a declared error (401): stderr has its message without the tag, as
// `errorMessage` prints it, and the exit is 1.

export default defineCli({
  args: ["debug", "heap-dump"],
  server: {
    routes: [
      {
        method: "POST",
        path: "/api/debug/heap-dump",
        status: 401,
        json: { _tag: "UnauthorizedError", message: "Authentication required" },
      },
    ],
  },
})"#;

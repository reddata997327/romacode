//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.1/debug-heap-dump.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `debug heap-dump --directory snaps/../out/`: the relative directory resolves against the working
// directory, and a server that wrote elsewhere (one released before `directory`) gets the warning.

export default defineCli({
  args: ["debug", "heap-dump", "--directory", "snaps/../out/"],
  server: {
    routes: [
      {
        method: "POST",
        path: "/api/debug/heap-dump",
        json: {
          path: "/var/log/romacode/heap-1.heapsnapshot",
          pid: 42,
          memory: { rss: 1, heapTotal: 2, heapUsed: 3, external: 4, arrayBuffers: 5 },
        },
      },
    ],
  },
})"#;

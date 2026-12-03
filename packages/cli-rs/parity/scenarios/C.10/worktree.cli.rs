//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/worktree.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { server, textStep } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `-w=feature --title "" --archived`: a worktree of the project, a new session in it titled after the
// message, archived before the prompt.


export default defineCli({
  args: [
    "run",
    "-w=feature",
    "--title",
    "",
    "--archived",
    "a message that is longer than fifty characters in total, surely",
  ],
  server: server({
    events: () => textStep("ok"),
    routes: [
      { method: "POST", path: "/api/worktree", json: { directory: "/tmp/wt/feature" } },
      { method: "PATCH", path: "/api/session/ses_run", status: 204 },
    ],
  }),
})"#;

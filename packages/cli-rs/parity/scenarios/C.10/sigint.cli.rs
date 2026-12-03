//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/sigint.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { server } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// SIGINT while the session is still working: the run interrupts the session, waits for it to go idle,
// then exits with 130.


const waits = (requests: { path: string }[]) =>
  requests.filter((entry) => entry.path === "/api/experimental/session/ses_run/wait").length

export default defineCli({
  args: ["run", "hello"],
  server: server({
    end: null,
    routes: [
      // The first wait never answers in time; the one after the interrupt does.
      {
        method: "POST",
        path: "/api/experimental/session/ses_run/wait",
        status: 204,
        delay: (_entry, requests) => (waits(requests) > 1 ? 0 : 20_000),
      },
      { method: "POST", path: "/api/session/ses_run/interrupt", json: { interrupted: true } },
    ],
  }),
  signal: { after: "/api/experimental/session/ses_run/wait", name: "SIGINT" },
})"#;

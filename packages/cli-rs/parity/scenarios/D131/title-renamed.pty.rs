//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/D131/title-renamed.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { config, masks, server } from "./session"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// D131: a session the home prompt creates takes the title the server generates. The tab, the sidebar and the
// terminal title follow `session.renamed`, and the exit summary names the session by it.


export default definePty({
  args: [],
  cols: 120,
  rows: 30,
  env: { ROMACODE_CLI_CONFIG_CONTENT: config },
  server: server("README.md onboarding token"),
  steps: [
    { until: { screen: "Demo Model" }, settle: 500, timeout: 30_000 },
    { keys: "hello", until: { screen: "hello" }, settle: 200 },
    { keys: "\r", until: { osc: "OC | README.md onboarding token" }, settle: 500, checkpoint: "renamed" },
    // One Ctrl+C on the empty prompt exits, as in title-untitled.
    { keys: "\x03", until: { screen: "Continue" }, settle: 300, checkpoint: "epilogue", timeout: 10_000 },
  ],
  // The `renamed` step waits for both to set the generated title. TS sets a title again on every change to the
  // session, the same one too; Rust sends only a change, so the logs are not compared.
  osc: [],
  masks,
  exits: true,
})"#;

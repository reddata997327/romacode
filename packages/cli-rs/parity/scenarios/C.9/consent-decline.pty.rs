//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.9/consent-decline.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { command } from "../../cli/client"
//   import { configFile, env, quote } from "../C.8/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `pair --remote` for the first time on a terminal: the warning and the consent prompt; N declines, says how to
// pair locally, and exits 0 without enabling remote access or recording consent.



// The command, its exit code, and then the config file: a refusal writes nothing.
const run = (side: "ts" | "rs") => [
  "sh",
  "-c",
  `${command(side, ["pair", "--remote"]).map(quote).join(" ")}; echo "exit $?"; cat ${quote("../" + configFile)} 2>&1 | sed 's/^cat: .*: /cat: /'`,
]

export default definePty({
  args: [],
  command: run,
  env,
  cols: 100,
  rows: 20,
  steps: [
    { until: { screen: "Expose your server to the internet?" }, settle: 300, checkpoint: "prompt", timeout: 30_000 },
    { keys: "n", until: { screen: "exit " }, settle: 300, checkpoint: "declined" },
  ],
  osc: [],
  exits: true,
})"#;

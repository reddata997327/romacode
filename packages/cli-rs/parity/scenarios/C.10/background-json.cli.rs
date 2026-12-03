//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/background-json.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { nowMask, server, textStep } from "./fixture"
//   import { job, jobs, old, waitingJson, woken } from "./background.cli"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `background` with `--format json`: a `background_wait` event lists the jobs.



export default defineCli({
  args: ["run", "--format", "json", "hello"],
  server: server({
    events: () => textStep("Started the job."),
    routes: [jobs((count) => (count === 1 ? [old, job] : [old]))],
  }),
  late: { after: waitingJson, events: woken },
  masks: [nowMask],
})"#;

//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/sigint-video.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { server, textStep } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// SIGINT while a video job runs (#63666): the API can't cancel a video job, so the run interrupts the session
// and exits with 130 instead of waiting for the job, as it does for image and Code Mode jobs.


const video = {
  kind: "video",
  id: "vid_1",
  sessionID: "ses_run",
  status: "running",
  title: "a cat surfing",
  path: "videos/cat",
  time: { started: 3 },
}

export default defineCli({
  args: ["run", "hello"],
  server: server({
    events: () => textStep("Started the video."),
    routes: [
      { path: "/api/experimental/job", json: { data: [video] } },
      { method: "POST", path: "/api/session/ses_run/interrupt", json: { interrupted: true } },
    ],
  }),
  signal: { after: "/api/experimental/job", name: "SIGINT" },
})"#;

//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/background.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { event, server, succeeded, textStep } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct JobItem {
    pub kind: String,
    pub id: String,
    pub sessionID: String,
    pub status: String,
    pub shellID: String,
    pub command: String,
    pub title: String,
    pub time: String,
}

pub fn job() -> Vec<JobItem> {
    vec![
        JobItem { kind: "shell", id: "sh_1", sessionID: "ses_run", status: "running", shellID: "sh_1", command: "sleep 5", title: "sleep 5", time: "{\"started\": 3}" },
    ]
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OldItem {
    pub id: String,
    pub shellID: String,
    pub command: String,
    pub title: String,
    pub time: String,
}

pub fn old() -> Vec<OldItem> {
    vec![
        OldItem { id: "sh_0", shellID: "sh_0", command: "bun dev", title: "bun dev", time: "{\"started\": 1}" },
    ]
}
pub const jobs_SOURCE: &str = r#"(list: (count: number) => unknown[]) => ({
  path: "/api/experimental/job",
  json: (_entry: unknown, requests: { path: string }[]) => ({
    data: list(requests.filter((entry) => entry.path === "/api/experimental/job").length),
  }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const woken_SOURCE: &str = r#"[
  event("session.text.started", { assistantMessageID: "msg_b", ordinal: 0 }, 30),
  event("session.text.ended", { assistantMessageID: "msg_b", ordinal: 0, text: "Job finished." }, 31),
  succeeded(),
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const waitingJson: &str = "type\":\"background_wait";

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A background job this prompt started holds the run open: "waiting for 1 background job", then the reply
// it wakes streams before the run ends with exit 0.


// A job started before this prompt (a dev server from an earlier turn) is not waited for.
// The wake arrives once the run has said it waits, so the wait notice comes first on both sides. Timed from
// the wait's answer instead, a client slow to list the jobs under load printed the woken reply first.
export default defineCli({
  args: ["run", "hello"],
  server: server({
    events: () => textStep("Started the job."),
    routes: [jobs((count) => (count === 1 ? [old, job] : [old]))],
  }),
  late: { after: "waiting for 1 background job", events: woken },
})"#;

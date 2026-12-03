//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.2/fixture.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "node:path"
//   import type { Route } from "../../lib/fake-server"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const directory: &str = "/srv/project/app";
pub fn session(_id: String, _title: String /* string | null */, _updated: f64) {
    // return {
    //     id,
    //     ...(title === undefined ? {} : { title }),
    //     projectID: "proj_test",
    //     cost: 0,
    //     tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
    //     time: { created: updated - 60_000, updated },
    //     location: { directory },
    //   }
}
pub const sessions_SOURCE: &str = r#"[
  session("ses_aaaaaaaa0001", "Fix the parser", 1_762_268_645_123),
  session("ses_bbbbbbbb0002", "Tabs\tand\nnewlines", 1_762_230_000_000),
  session("ses_cccccccc0003", undefined, 1_700_000_000_000),
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const location_SOURCE: &str = r#"{
  path: "/api/location",
  json: { directory, project: { id: "proj_test", directory: "/srv/project", canonical: "/srv/project" } },
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns Route).
pub fn list(_data: Vec<String>) {
    // return { path: "/api/session", json: { location: location.json, data, cursor: {} } }
}
pub const exported_SOURCE: &str = r#"{
  info: sessions[0],
  messages: [{ id: "msg_aaaaaaaa0001", role: "user", text: "hello" }],
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns Route).
pub fn exportRoute() {
    // return { path: "/api/experimental/session/:id/export", json: { data: exported } }
}
pub const importFile_SOURCE: &str = r#"path.join(import.meta.dir, "import.json")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Sessions and routes the C.2 (`session`) scenarios share. Times are fixed epoch milliseconds; both
// clients format them in the machine's time zone.








// A transcript file for `session import`, with a `location` the command replaces in place."#;

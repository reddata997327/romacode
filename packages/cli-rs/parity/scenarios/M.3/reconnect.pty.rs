//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/M.3/reconnect.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { DROP, type Logged } from "../../lib/fake-server"
//   import { definePty } from "../../pty/run"
//   import { config, leave, opened, server, shellPermission } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A permission waits when mini opens the session. The event stream drops while another client answers it, so
// no `permission.replied` arrives: the reconnect lists the requests again and the composer comes back.



const lists = (requests: Logged[]) => requests.filter((entry) => entry.path === "/api/session/ses_mini/permission")
const base = server()

export default definePty({
  args: ["mini", "-s", "ses_mini"],
  cols: 80,
  rows: 24,
  server: {
    ...base,
    routes: [
      {
        path: "/api/session/ses_mini/permission",
        json: (_entry: Logged, requests: Logged[]) => ({ data: lists(requests).length === 1 ? [shellPermission] : [] }),
        thenDelay: 1500,
        then: (_entry: Logged, requests: Logged[]) => (lists(requests).length === 1 ? [DROP] : []),
      },
      ...(base.routes ?? []),
    ],
  },
  setup: (root) => config(root),
  steps: [
    { ...opened, until: { screen: "Permission required" }, checkpoint: "asked" },
    { until: { screen: "ctrl+p menu" }, settle: 800, checkpoint: "reconnected" },
    ...leave,
  ],
  exits: true,
  requests: "writes",
})"#;

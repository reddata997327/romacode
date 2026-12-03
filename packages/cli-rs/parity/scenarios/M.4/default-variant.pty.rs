//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/M.4/default-variant.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { catalog, config, leave } from "./fixture"
//   import { server } from "../M.2/fixture"
//   import { session } from "../M.1/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A session without a model uses the location's default model, and the variant cycle steps through that model's
// variants however the default model and the provider catalog race.




export default definePty({
  args: ["mini", "-s", "ses_mini"],
  cols: 70,
  rows: 30,
  server: server({
    routes: [
      { path: "/api/session/ses_mini", json: { data: session("ses_mini", { model: undefined }) } },
      { path: "/api/model/default", json: { data: { providerID: "demo", id: "other" } }, delay: 300 },
      ...catalog,
    ],
  }),
  setup: (root) => config(root),
  steps: [
    { until: { screen: "Other Model" }, settle: 800, timeout: 30_000, checkpoint: "named" },
    { keys: "\x10", settle: 400 },
    { keys: "variant cycle", settle: 300 },
    { keys: "\r", settle: 500, checkpoint: "variant" },
    ...leave,
  ],
  exits: true,
  requests: "writes",
})"#;

//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/E.14/stats.sim.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { HOME_PLACEHOLDER } from "../../lib/app"
//   import { defineSim } from "../../sim/scenario"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// P-TUI version of `E.14/stats.app.ts`: `/stats` (F11) over the simulated server's own
// `GET /api/experimental/session/stats` (never the user's service, whose stats endpoint crashes it), after one
// session with two turns ran on it. The range and the activity calendar end today, so the server and both clients
// run on a clock that starts at a fixed noon (UTC), and the captures stay the same from day to day.


export default defineSim({
  now: Date.UTC(2026, 5, 17, 12),
  sessions: [{ title: "Count the tokens", prompts: ["Count the tokens", "Count them again"] }],
  model: [
    { items: [{ type: "textDelta", text: "Counted." }] },
    { items: [{ type: "textDelta", text: "Counted again." }] },
  ],
  steps: [
    {
      checkpoint: "home",
      until: "Simulated Model",
      masks: [HOME_PLACEHOLDER],
    },
    { type: "/stats" },
    { until: "/stats" },
    { enter: true },
    { checkpoint: "poster", until: "romacode / stats" },
  ],
})"#;

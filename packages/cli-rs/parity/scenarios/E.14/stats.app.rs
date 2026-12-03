//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/E.14/stats.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineApp, HOME_PLACEHOLDER } from "../../lib/app"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `/stats` (F11): the stats route over a recorded `GET /api/experimental/session/stats` (never the live
// service, whose stats endpoint crashes it): the range, the token total in large digits, the activity calendar,
// and the streak, active days, and sessions. Escape goes back home. The range runs from noon to noon UTC, so
// its local dates are the same in UTC and in Central European time.

const day = 86_400_000
const from = Date.UTC(2026, 0, 1, 12)
const to = from + 27 * day

export default defineApp({
  config: { experimental: { "new-designs": true } },
  routes: [
    {
      path: "/api/experimental/session/stats",
      json: {
        data: {
          range: { from, to },
          sessions: 42,
          subagents: 3,
          prompts: 120,
          steps: 300,
          tokens: { input: 1_000_000, output: 200_000, reasoning: 34_000, cache: { read: 0, write: 0 } },
          cost: 12.5,
          tools: { mode: "none" },
          activeDays: 9,
          streak: 4,
          activity: [
            { date: "2026-01-02", steps: 3 },
            { date: "2026-01-05", steps: 12 },
            { date: "2026-01-06", steps: 7 },
            { date: "2026-01-12", steps: 30 },
            { date: "2026-01-20", steps: 1 },
          ],
          models: [],
        },
      },
    },
  ],
  steps: [
    {
      checkpoint: "home",
      until: "/tmp/romacode/packages/tui:main",
      masks: [HOME_PLACEHOLDER],
    },
    { type: "/stats" },
    { keys: ["enter"] },
    { checkpoint: "poster", until: "romacode / stats" },
  ],
})"#;

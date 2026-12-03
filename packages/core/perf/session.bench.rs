//! Rust counterpart of the TypeScript module `romacode/packages/core/perf/session.bench.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { bench, script } from "@hona/strobe"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A scripted agent session through the real SessionStep.attempt, each model response 400 ms after
// the request, with snapshots on (a real store) or off. Compare the two series for what snapshots add
// to a session's wall time; compare base and head for whether a change moved either.
export default bench({
  targets: { core: script("./snapshot.ts") },
  params: { snapshots: ["on", "off"], fixture: { run: ["romacode"], more: ["medium"] } },
  async setup(ctx) {
    await ctx.call("prepare", ctx.params.fixture)
  },
  cases: {
    "an agent session of 15 steps": {
      primary: "run.duration",
      metrics: ["count.git"],
      async run(ctx) {
        ctx.count("git", await ctx.call<number>("session", ctx.params.snapshots, 400))
      },
      reset: (ctx) => ctx.call("resetFixture"),
    },
  },
})"#;

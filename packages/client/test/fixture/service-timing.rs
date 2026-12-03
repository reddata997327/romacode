//! Rust counterpart of the TypeScript module `romacode/packages/client/test/fixture/service-timing.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { type EnsureTiming, withEnsureTiming } from "../../src/service-timing"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn accelerate(_fn: String /* (options?: A) => B */) {
    // return (options: A, overrides?: Partial<EnsureTiming>) =>
    //     fn(withEnsureTiming(options, overrides === undefined ? timing : { ...timing, ...overrides }))
}
// Original TypeScript signature (async in the original).
pub fn waitForExit(_pid: f64) {
    // for (let attempt = 0; attempt < 600; attempt++) {
    //     try {
    //       process.kill(pid, 0)
    //     } catch {
    //       return
    //     }
    //     await Bun.sleep(5)
    //   }
    //   throw new Error(`Timed out waiting for process ${pid}`)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const timing: Partial<EnsureTiming> = {
  pollInterval: 20,
  requestTimeout: 100,
  spawnDelay: 200,
  maxSpawnDelay: 1_200,
  stopPollInterval: 5,
  stopPollAttempts: 30,
}"#;

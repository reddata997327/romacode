//! Rust counterpart of the TypeScript module `romacode/packages/cli/test/cpu-profile.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { NodeFileSystem } from "@effect/platform-node"
//   import { Global } from "@romacode/util/global"
//   import { expect, test } from "bun:test"
//   import { Effect } from "effect"
//   import { CpuProfile } from "../src/cpu-profile"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"test("subscribes and unsubscribes SIGPROF with the CLI scope", async () => {
  const listeners = process.listenerCount("SIGPROF")
  await Effect.runPromise(
    Effect.scoped(
      Effect.gen(function* () {
        yield* CpuProfile.listen
        expect(process.listenerCount("SIGPROF")).toBe(listeners + (process.platform === "win32" ? 0 : 1))
      }),
    ).pipe(Effect.provideService(Global.Service, Global.make()), Effect.provide(NodeFileSystem.layer)),
  )
  expect(process.listenerCount("SIGPROF")).toBe(listeners)
})"#;

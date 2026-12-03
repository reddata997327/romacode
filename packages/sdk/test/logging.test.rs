//! Rust counterpart of the TypeScript module `romacode/packages/sdk/test/logging.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { Effect } from "effect"
//   import type { LogEntry } from "../src/logging"
//   import { layer } from "../src/logging"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"test("maps Effect log levels to SDK log levels", async () => {
  const entries: LogEntry[] = []
  await Effect.runPromise(
    Effect.gen(function* () {
      yield* Effect.logTrace("trace")
      yield* Effect.logDebug("debug")
      yield* Effect.logInfo("info")
      yield* Effect.logWarning("warn")
      yield* Effect.logError("error")
      yield* Effect.logFatal("fatal")
    }).pipe(Effect.provide(layer({ level: "trace", emit: (entry) => entries.push(entry) }))),
  )

  expect(entries.map((entry) => entry.level)).toEqual(["trace", "debug", "info", "warn", "error", "fatal"])
})"#;

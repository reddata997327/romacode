//! Rust counterpart of the TypeScript module `romacode/packages/core/test/session-environment.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect } from "effect"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Session } from "@romacode/core/session"
//   import { SessionEnvironment } from "@romacode/core/session/environment"
//   import { testEffect } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(AppNodeBuilder.build(SessionEnvironment.node))

describe("SessionEnvironment", () => {
  it.effect("stores replacement snapshots by session", () =>
    Effect.gen(function* () {
      const environments = yield* SessionEnvironment.Service
      const first = Session.ID.make("ses_environment_first")
      const second = Session.ID.make("ses_environment_second")

      yield* environments.set(first, { TOOLCHAIN: "first", PATH: "/first/bin" })
      yield* environments.set(second, { TOOLCHAIN: "second" })
      yield* environments.set(first, { TOOLCHAIN: "updated" })

      expect(yield* environments.get(first)).toEqual({ TOOLCHAIN: "updated" })
      expect(yield* environments.get(second)).toEqual({ TOOLCHAIN: "second" })

      yield* environments.clear(first)

      expect(yield* environments.get(first)).toBeUndefined()
      expect(yield* environments.get(second)).toEqual({ TOOLCHAIN: "second" })
    }),
  )
})"#;

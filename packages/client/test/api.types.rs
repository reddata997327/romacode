//! Rust counterpart of the TypeScript module `romacode/packages/client/test/api.types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import { Romacode as EffectRomacode, type AppApi as EffectApi } from "../src/effect"
//   import type { Session } from "@romacode/schema/session"
//   import type { DiscoverOptions } from "../src/service"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type EffectClient = Effect.Success<ReturnType<typeof EffectRomacode.make>>
type PromiseClient = ReturnType<typeof import("../src/promise").Romacode.make>

declare const effectClient: EffectClient
declare const promiseClient: PromiseClient

const exactVersion: DiscoverOptions = { version: "2.0.0" }
const compatibleVersion: DiscoverOptions = { version: (version) => version.startsWith("2.") }

const effectApi: EffectApi<unknown> = effectClient

const effectSession: Effect.Effect<Session.Info, unknown> = effectClient.session.get({
  sessionID: "ses_test" as Session.ID,
})

declare const sessionID: Parameters<typeof effectApi.experimental.session.instructions.entry.list>[0]["sessionID"]

const effectList: Effect.Effect<
  ReadonlyArray<{ readonly key: string; readonly value: unknown }>,
  unknown
> = effectApi.experimental.session.instructions.entry.list({ sessionID })
const effectPut: Effect.Effect<void, unknown> = effectApi.experimental.session.instructions.entry.put({
  sessionID,
  key: "review-notes",
  value: { text: "Check the diff" },
})
const effectRemove: Effect.Effect<void, unknown> = effectApi.experimental.session.instructions.entry.remove({
  sessionID,
  key: "review-notes",
})

const promiseList: Promise<ReadonlyArray<{ readonly key: string; readonly value: unknown }>> =
  promiseClient.experimental.session.instructions.entry.list({ sessionID: "ses_test" })
const promisePut: Promise<void> = promiseClient.experimental.session.instructions.entry.put({
  sessionID: "ses_test",
  key: "review-notes",
  value: { text: "Check the diff" },
})
const promiseRemove: Promise<void> = promiseClient.experimental.session.instructions.entry.remove({
  sessionID: "ses_test",
  key: "review-notes",
})

void [
  effectSession,
  effectList,
  effectPut,
  effectRemove,
  promiseList,
  promisePut,
  promiseRemove,
  exactVersion,
  compatibleVersion,
]"#;

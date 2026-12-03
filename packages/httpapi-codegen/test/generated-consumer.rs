//! Rust counterpart of the TypeScript module `romacode/packages/httpapi-codegen/test/generated-consumer.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Stream } from "effect"
//   import { HttpClient } from "effect/http"
//   import { ClientError, Romacode } from "./generated"
//   import { Missing } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const program_SOURCE: &str = r#"Romacode.make().pipe(
  Effect.map((client) => {
    const health = client.session.health()
    const list = client.session.list()
    const filtered = client.session.list({ archived: true })
    const get = client.session.get({ sessionID: "session" })
    const interrupt = client.session.interrupt({ sessionID: "session" })
    const configure = client.session.configure({
      sessionID: "session",
      dryRun: true,
      traceID: "trace",
      payload: { type: "local", command: ["romacode"] },
    })
    const status = client.status()
    const subscribe = client.event.subscribe()

    const _health: Effect.Effect<string, ClientError> = health
    const _list: Effect.Effect<ReadonlyArray<string>, ClientError> = list
    const _filtered: Effect.Effect<ReadonlyArray<string>, ClientError> = filtered
    const _get: Effect.Effect<string, Missing | ClientError> = get
    const _interrupt: Effect.Effect<void, ClientError> = interrupt
    const _configure: Effect.Effect<string, ClientError> = configure
    const _status: Effect.Effect<string, ClientError> = status
    const _subscribe: Stream.Stream<{ readonly type: string }, ClientError> = subscribe

    return { _health, _list, _filtered, _get, _interrupt, _configure, _status, _subscribe }
  }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const requiresHttpClient_SOURCE: &str = r#"program"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

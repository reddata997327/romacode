//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/session-update.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { Plugin } from "@romacode/core/plugin"
//   import { PluginHost } from "@romacode/core/plugin/host"
//   import { Session } from "@romacode/core/session"
//   import { Effect } from "effect"
//   import { testEffect } from "../lib/effect"
//   import { PluginTestLayer } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(PluginTestLayer)

it.live("plugins archive sessions through session.update", () =>
  Effect.gen(function* () {
    const plugins = yield* Plugin.Service
    const sessions = yield* Session.Service
    const context = yield* PluginHost.make(plugins, "test")
    const session = yield* context.session.create()

    yield* context.session.update({ sessionID: session.id, archived: true })
    const archived = yield* sessions.get(session.id)
    expect(archived.time.archived).toBeDefined()

    yield* context.session.update({ sessionID: session.id, title: "still archived" })
    expect((yield* sessions.get(session.id)).time.archived).toEqual(archived.time.archived)
  }),
)

it.live("plugins unarchive sessions through session.update", () =>
  Effect.gen(function* () {
    const plugins = yield* Plugin.Service
    const sessions = yield* Session.Service
    const context = yield* PluginHost.make(plugins, "test")
    const session = yield* context.session.create()
    yield* sessions.archive(session.id)

    yield* context.session.update({ sessionID: session.id, archived: false })
    expect((yield* sessions.get(session.id)).time.archived).toBeUndefined()
  }),
)"#;

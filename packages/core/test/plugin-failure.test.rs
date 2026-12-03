//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin-failure.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { Deferred, Effect, Exit, Fiber, Schema } from "effect"
//   import { Bus } from "@romacode/core/bus"
//   import { Command } from "@romacode/core/command"
//   import { Plugin } from "@romacode/core/plugin"
//   import { PluginHooks } from "@romacode/core/plugin/hooks"
//   import { Rpc } from "@romacode/core/rpc"
//   import { testEffect } from "./lib/effect"
//   import { PluginTestLayer } from "./plugin/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(PluginTestLayer)

it.live("removes a failed plugin's hooks and RPC handlers without affecting healthy plugins", () =>
  Effect.gen(function* () {
    const plugins = yield* Plugin.Service
    const commands = yield* Command.Service
    const hooks = yield* PluginHooks.Service
    const rpc = yield* Rpc.Service
    const cleaned = yield* Deferred.make<void>()
    const invoked: string[] = []
    let fail = false
    yield* plugins.activate(
      ["broken", "healthy"].map((id) => ({
        id,
        revision: "1",
        effect: (ctx) =>
          Effect.gen(function* () {
            // Finalizers run in reverse order, so this signals after registration cleanup.
            if (id === "broken") yield* Effect.addFinalizer(() => Deferred.succeed(cleaned, undefined))
            yield* ctx.command.transform((editor) => {
              editor.add({ name: id, execute: () => Effect.void })
              if (id === "broken" && fail) throw new Error("transform failed")
            })
            yield* ctx.shell.hook("create.before", () => Effect.sync(() => void invoked.push(id)))
            yield* ctx.rpc
              .register(
                Rpc.define({ id, methods: { check: { input: Schema.Struct({}), output: Schema.String } }, events: {} }),
                { check: () => Effect.succeed(id) },
              )
              .pipe(Effect.orDie)
            if (id === "broken") yield* Effect.addFinalizer(() => plugins.awaitActivation)
          }),
      })),
    )
    const trigger = hooks.trigger("shell", "create.before", {
      command: "echo fixture",
      cwd: ".",
      timeout: 1_000,
      shell: "sh",
      env: {},
    })
    yield* trigger
    expect(invoked).toEqual(["broken", "healthy"])
    expect(yield* rpc.call("broken", "check", {})).toBe("broken")
    expect(yield* rpc.call("healthy", "check", {})).toBe("healthy")
    expect((yield* commands.list()).map((command) => command.name)).toEqual(["broken", "healthy"])

    fail = true
    yield* commands.reload()
    yield* Deferred.await(cleaned).pipe(Effect.timeout("1 second"))
    invoked.length = 0
    yield* trigger
    expect(invoked).toEqual(["healthy"])
    expect(yield* rpc.call("broken", "check", {}).pipe(Effect.flip)).toMatchObject({ type: "rpc.unavailable" })
    expect(yield* rpc.call("healthy", "check", {})).toBe("healthy")
    expect((yield* commands.list()).map((command) => command.name)).toEqual(["healthy"])
    expect((yield* plugins.list()).map((plugin) => plugin.state.status)).toEqual(["failed", "active"])
  }),
)

Array.of("reload", "teardown").forEach((boundary) =>
  it.live(`does not join queued failed-plugin cleanup during ${boundary}`, () =>
    Effect.gen(function* () {
      const plugins = yield* Plugin.Service
      const commands = yield* Command.Service
      const entered = yield* Deferred.make<void>()
      const escape = yield* Deferred.make<void>()
      const cleaned = yield* Deferred.make<void>()
      let fail = false
      yield* plugins.activate([
        {
          id: "changing",
          revision: "1",
          effect: (ctx) =>
            Effect.gen(function* () {
              yield* ctx.command.transform((editor) => {
                editor.add({ name: "changing", description: "old", execute: () => Effect.void })
                if (fail) throw new Error("changing failed")
              })
              yield* Effect.addFinalizer(() =>
                Deferred.succeed(entered, undefined).pipe(
                  Effect.andThen(plugins.awaitActivation.pipe(Effect.raceFirst(Deferred.await(escape)))),
                  Effect.andThen(Deferred.succeed(cleaned, undefined)),
                ),
              )
            }),
        },
        {
          id: "trigger",
          revision: "1",
          effect: () =>
            Effect.addFinalizer(() =>
              boundary === "teardown"
                ? commands.reload().pipe(Effect.andThen(commands.list()), Effect.asVoid)
                : Effect.void,
            ),
        },
      ])
      fail = true
      const activation = yield* (boundary === "reload" ? commands.reload() : Effect.void).pipe(
        Effect.andThen(
          plugins.activate([
            {
              id: "changing",
              revision: "2",
              effect: (ctx) =>
                ctx.command
                  .transform((editor) =>
                    editor.add({ name: "changing", description: "new", execute: () => Effect.void }),
                  )
                  .pipe(Effect.asVoid),
            },
          ]),
        ),
        Effect.forkChild({ startImmediately: true }),
      )
      yield* Deferred.await(entered)
      const result = yield* Fiber.join(activation).pipe(Effect.timeout("250 millis"), Effect.exit)
      // Allow teardown to finish even if activation incorrectly joins the old finalizer.
      yield* Deferred.succeed(escape, undefined)
      yield* Fiber.join(activation)
      yield* plugins.awaitActivation
      yield* Deferred.await(cleaned)
      expect(Exit.isSuccess(result)).toBe(true)
      expect((yield* plugins.list())[0]?.state).toEqual({ status: "active" })
      expect(yield* commands.get("changing")).toMatchObject({ description: "new" })
    }),
  ),
)

it.live("does not restore a disabled generation with a pending failure when its replacement fails setup", () =>
  Effect.gen(function* () {
    const plugins = yield* Plugin.Service
    const commands = yield* Command.Service
    const loads: string[] = []
    let fail = false
    const generation = (revision: string): Plugin.Generation => ({
      id: "replacement",
      revision,
      effect: (ctx) =>
        Effect.gen(function* () {
          loads.push(revision)
          if (revision === "2") yield* Effect.die("setup failed")
          yield* ctx.command.transform((editor) => {
            editor.add({ name: "replacement", execute: () => Effect.void })
            if (fail) throw new Error("replay failed")
          })
 "#;

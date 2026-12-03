//! Rust counterpart of the TypeScript module `romacode/packages/sdk/test/instances-lifecycle.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { Instance } from "@romacode/core/instance/service"
//   import { Session } from "@romacode/core/session"
//   import { Location } from "@romacode/schema/location"
//   import { AbsolutePath } from "@romacode/schema/schema"
//   import { Context, Deferred, Effect, Exit, Fiber, Layer } from "effect"
//   import { tmpdirScoped } from "../../core/test/fixture/tmpdir"
//   import { testEffect } from "../../core/test/lib/effect"
//   import { EmbeddedHost } from "../src/internal/host"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(Layer.empty)

it.live("a cancelled borrower cannot strand a later failed instance construction", () =>
  Effect.gen(function* () {
    const directory = yield* tmpdirScoped()
    const started = yield* Deferred.make<Fiber.Fiber<unknown, unknown>>()
    const release = yield* Deferred.make<void>()
    const acquired: number[] = []
    const released: number[] = []
    const host = yield* Effect.acquireRelease(
      EmbeddedHost.create({
        config: { directory: directory.path, project: false, content: "{}" },
        models: { fetch: false },
        fs: { filewatcher: false },
        instances: {
          key: () => "shared",
          configure: () =>
            Effect.gen(function* () {
              const attempt = acquired.length + 1
              yield* Effect.acquireRelease(
                Effect.sync(() => acquired.push(attempt)),
                () => Effect.sync(() => released.push(attempt)),
              )
              if (attempt !== 1) return { plugins: [] }
              yield* Effect.withFiber((fiber) => Deferred.succeed(started, fiber))
              yield* Deferred.await(release)
              return yield* Effect.fail(new Error("Configuration unavailable"))
            }),
        },
      }),
      (host) => Effect.promise(host.close),
    )
    const services = yield* host.runtime.contextEffect
    const instances = Context.get(services, Instance.Service)
    const sessions = Context.get(services, Session.Service)
    const session = yield* sessions.create({
      location: Location.Ref.make({ directory: AbsolutePath.make(directory.path) }),
    })
    expect(acquired).toEqual([])

    const borrower = yield* Effect.void.pipe(instances.provide(session), Effect.forkScoped)
    const lookup = yield* Deferred.await(started)
    yield* Fiber.interrupt(borrower)
    expect(released).toEqual([])
    yield* Deferred.succeed(release, undefined)
    expect(Exit.isFailure(yield* Fiber.await(lookup).pipe(Effect.timeout("1 second")))).toBe(true)
    expect(released).toEqual([1])

    yield* Effect.void.pipe(instances.provide(session))
    expect(acquired).toEqual([1, 2])
    expect(released).toEqual([1])

    yield* Effect.promise(host.close)
    expect(released).toEqual([1, 2])
  }),
)"#;

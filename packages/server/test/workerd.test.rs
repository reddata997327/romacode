//! Rust counterpart of the TypeScript module `romacode/packages/server/test/workerd.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { Clock, Context, Deferred, Effect, Layer, Option, Result, Schema, Sink, Stream } from "effect"
//   import { ChildProcessSpawner } from "effect/process"
//   import { TestClock } from "effect/testing"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Environment, makeFiles, makeMemoryDriver } from "@romacode/core/environment/index"
//   import { FileSystem } from "@romacode/core/filesystem"
//   import { Database } from "@romacode/core/database/database"
//   import { Location } from "@romacode/core/location"
//   import { LocationServiceMap } from "@romacode/core/location-service-map"
//   import { Image } from "@romacode/core/image"
//   import { Identity } from "@romacode/core/machine/identity"
//   import { Machine } from "@romacode/core/machine/index"
//   import { Iroh } from "@romacode/core/machine/iroh"
//   import { Join } from "@romacode/core/machine/join"
//   import { Link } from "@romacode/core/machine/link"
//   import { Machines } from "@romacode/core/machine/machines"
//   import { Noise } from "@romacode/core/machine/noise"
//   import { Project } from "@romacode/core/project"
//   import { Pty } from "@romacode/core/pty"
//   import { ProjectTable } from "@romacode/core/project/sql"
//   import { AbsolutePath, RelativePath } from "@romacode/core/schema"
//   import { Snapshot } from "@romacode/core/snapshot"
//   import { Vcs } from "@romacode/core/vcs"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Covers the profile's replacement graph composing and the database booting
// through the injected Durable Object storage.
it.live("boots the workerd profile over durable object storage", () =>
  Effect.gen(function* () {
    const handler = yield* ServerWorkerd.create({
      storage: makeDurableObjectStorage(),
      password: "secret",
      app: { version: "workerd-test" },
      config: { content: "{}" },
    })

    const unauthorized = yield* Effect.promise(() => handler(new Request("http://romacode.local/api/info")))
    expect(unauthorized.status).toBe(401)

    const status = yield* Effect.promise(() =>
      handler(
        new Request("http://romacode.local/api/info", {
          headers: { authorization: `Basic ${btoa("romacode:secret")}` },
        }),
      ),
    )
    expect(status.status).toBe(200)

    const body: unknown = yield* Effect.promise(() => status.json())
    expect(body).toMatchObject({ version: "workerd-test" })

    // alarm() runs cleanly as a no-op when no workspaces are pending suspension.
    yield* Effect.promise(() => handler.alarm())
  }),
)

it.live("answers 503 for filesystem and pty routes on a bare workerd location", () =>
  Effect.gen(function* () {
    const handler = yield* ServerWorkerd.create({
      storage: makeDurableObjectStorage(),
      password: "secret",
      app: { version: "workerd-test" },
      config: { content: "{}" },
    })
    const authorization = `Basic ${btoa("romacode:secret")}`
    const request = (method: string, path: string, body?: string, contentType = "application/json") =>
      Effect.promise(() =>
        handler(
          new Request(`http://romacode.local${path}`, {
            method,
            headers: { authorization, ...(body === undefined ? {} : { "content-type": contentType }) },
            body,
          }),
        ),
      )
    const expectUnavailable = (service: string, method: string, path: string, body?: string, contentType?: string) =>
      Effect.gen(function* () {
        const response = yield* request(method, path, body, contentType)
        expect(response.status).toBe(503)
        expect(yield* Effect.promise(() => response.json())).toMatchObject({
          _tag: "ServiceUnavailableError",
          service,
        })
      })

    yield* expectUnavailable("filesystem", "GET", "/api/fs/list?location[directory]=/")
    yield* expectUnavailable("filesystem", "GET", "/api/fs/read/a.txt?location[directory]=/")
    yield* expectUnavailable("filesystem", "GET", "/api/fs/find?location[directory]=/&query=a")
    yield* expectUnavailable(
      "filesystem",
      "POST",
      "/api/experimental/fs/write?location[directory]=/&path=/out.txt",
      "unavailable",
      "application/octet-stream",
    )
    yield* expectUnavailable("pty", "POST", "/api/pty?location[directory]=/", "{}")
  }),
)

it.effect("serves the bundled models.dev snapshot unless fetching is turned back on", () =>
  Effect.sync(() => {
    const storage = makeDurableObjectStorage()
    expect(ServerWorkerd.serverOptions({ storage }).models).toEqual({ fetch: false })
    expect(ServerWorkerd.serverOptions({ storage, models: { fetch: true } }).models).toEqual({ fetch: true })
  }),
)

it.effect("fails Npm.add with a clear workerd error instead of running the installer", () =>
  Effect.gen(function* () {
    const npm = yield* Npm.Service
    const error = yield* npm.add("some-package").pipe(Effect.flip)
    expect(error).toBeInstanceOf(Npm.InstallFailedError)
    expect(String(error.cause)).toContain("Npm.add is not supported in this runtime")
  }).pipe(
    Effect.provide(AppNodeBuilder.build(Npm.node, ServerWorkerd.replacements({ storage: makeDurableObjectStorage() }))),
  ),
)

it.effect("marks the workerd environment non-local and omits rg", () =>
  Effect.gen(function* () {
    const environment = yield* Environment.Service
    expect(environment.id).toBe(Environment.localID)
    expect(environment.local).toBe(false)
    expect(environment.rg).toBeUndefined()
  }).pipe(
    Effect.provide(
      AppNodeBuilder.build(Environment.node, [
        ...ServerWorkerd.replacements({ storage: makeDurableObjectStorage() }),
        Location.node.replace(
          Layer.succeed(Location.Service, Location.Service.of(location({ directory: AbsolutePath.make("/") }))),
        ),
      ]),
    ),
  ),
)

it.effect("persists machine Identity in Durable Object KV storage without filesystem access", () =>
  Effect.gen(function* () {
    const storage = makeDurableObjectStorage()
    const layer = AppNodeBuilder.build(Identity.node, ServerWorkerd.replacements({ storage }))
    const first = yield* Effect.flatMap(Identity.Service, (id) => id.publicKey()).pipe(Effect.provide(layer))
    expect(first.length).toBe(32)

    const restarted = AppNodeBuilder.build(Identity.node, ServerWorkerd.replacements({ storage }))
    const second = yield* Effect.flatMap(Identity.Service, (id) => id.publicKey()).pipe(Effect.provide(restarted))
    expect(second).toEqual(first)
  }),
)

it.effect("closes workerd workspace connections immediately and suspends idle workspaces via DO storage alarm", () =>
  Effect.gen(function* () {
    const storage = makeDurableObjectStorage()
    const suspended: Workspace.ID[] = []
    const memory = makeMemoryDriver()
    const fakeDriver = WorkspaceDriver.make({
      create: (input) => Effect.succeed({ binding: { workspaceID: input.workspaceID } }),
      connect: () => Effect.succeed(memory),
      suspendForIdle: (input) => Effect.sync(() => void suspended.push(input.workspaceID)),
      destroy: () => Effect.void,
    })
    const layer = AppNodeBuilder.build(Workspace.node, [
      ...ServerWorkerd.replacements({ storage }),
      WorkspaceDriver.node.replace(WorkspaceDriver.registryNode({ fake: fakeDriver })),
    ])

    const workspaceID = yield* Workspace.Service.use((workspace) =>
      Effect.gen(function* () {
        const id = yield* workspace.attach({ provider: "fake", binding: { host: "sandbox" } }"#;

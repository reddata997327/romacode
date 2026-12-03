//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/module.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { cp, mkdir } from "node:fs/promises"
//   import path from "node:path"
//   import { Brand, Cause, Deferred, Effect, Exit, Fiber, Layer, Option, Schedule, Schema, Scope, Stream } from "effect"
//   import { Agent } from "@romacode/schema/agent"
//   import { Session } from "@romacode/schema/session"
//   import { SessionMessage } from "@romacode/schema/session-message"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Watcher } from "@romacode/core/filesystem/watcher"
//   import { Plugin } from "@romacode/core/plugin"
//   import { PluginModule } from "@romacode/core/plugin/module"
//   import { Rpc } from "@romacode/core/rpc"
//   import { Tool } from "@romacode/core/tool"
//   import { execute } from "@romacode/core/tool/runtime"
//   import { Global } from "@romacode/util/global"
//   import { Npm } from "@romacode/util/npm"
//   import { createForeignPackageFilter, ensurePluginRuntime } from "@romacode/plugin/runtime"
//   import { createLoader, discoverPluginRuntimeSpecifiers, pluginRuntimeLoaderCode } from "@romacode/plugin/runtime-modules"
//   import { tempGlobalLayer } from "../fixture/global"
//   import { setOrganizationPolicy } from "../fixture/policy"
//   import { tmpdirScoped } from "../fixture/tmpdir"
//   import { testEffect } from "../lib/effect"
//   import { noToolCalls } from "../lib/tool"
//   import { PluginTestLayer } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const depToolInput_SOURCE: &str = r#"Schema.Struct({
  mode: Schema.String.pipe(Schema.withDecodingDefault(Effect.succeed("from-dep"))),
  count: Schema.Int,
  code: Schema.Trim.check(Schema.isPattern(/^v[0-9]+$/)),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const depCaptured_SOURCE: &str = r#"{ Effect, Schema, some }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const captured_SOURCE: &str = r#"{
  plugin: { Effect, Schema, some, nominal },
  dep: depCaptured,
  pluginCount: -1,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"ensurePluginRuntime()

const it = testEffect(
  Layer.mergeAll(
    PluginTestLayer,
    AppNodeBuilder.build(Npm.node, [Global.node.replace(tempGlobalLayer)]),
    Watcher.layer().pipe(Layer.provide(Watcher.nativeLayer)),
  ),
)

it.live("watches creation of an external helper with missing parent directories", () =>
  Effect.gen(function* () {
    const directory = yield* tmpdirScoped()
    const entry = path.join(directory.path, "plugin/index.ts")
    yield* Effect.promise(() => Bun.write(entry, 'export { default } from "../shared/new/nested/helper.ts"'))
    const modules = yield* PluginModule.make()
    const operation = { type: "add" as const, target: path.dirname(entry), options: {} }
    expect(Exit.isFailure(yield* modules.load(operation).pipe(Effect.exit))).toBe(true)
    // Parcel's Windows backend starts reading changes on its own thread after subscribe resolves, so a file created
    // right away can go unseen. Create probe directories, one event each, until the watch reports one.
    const armed = yield* modules.changes().pipe(Stream.runHead, Effect.forkScoped({ startImmediately: true }))
    let probes = 0
    yield* Effect.promise(() => mkdir(path.join(directory.path, `probe-${probes++}`))).pipe(
      Effect.andThen(Fiber.join(armed).pipe(Effect.timeout("500 millis"))),
      Effect.retry(Schedule.forever),
      Effect.timeout("10 seconds"),
    )
    const changed = yield* modules
      .changes()
      .pipe(Stream.runHead, Effect.timeout("5 seconds"), Effect.forkScoped({ startImmediately: true }))
    yield* Effect.promise(() =>
      Bun.write(
        path.join(directory.path, "shared/new/nested/helper.ts"),
        'export default { id: "appeared", async setup() {} }',
      ),
    )
    yield* Fiber.join(changed)
    const loaded = yield* modules.load(operation)
    expect(loaded).toMatchObject({ id: "appeared" })
  }),
)

it.live("interrupts pending watcher setup when the loader scope closes during module evaluation", () =>
  Effect.gen(function* () {
    const directory = yield* tmpdirScoped()
    const entry = path.join(directory.path, "index.ts")
    const entered = path.join(directory.path, "entered")
    const release = path.join(directory.path, "release")
    const started = yield* Deferred.make<void>()
    const stopped = yield* Deferred.make<void>()
    const gate = yield* Deferred.make<void>()
    const scope = yield* Scope.make()
    yield* Effect.addFinalizer(() =>
      Effect.promise(() => Bun.write(release, "release")).pipe(
        Effect.andThen(Deferred.succeed(gate, undefined)),
        Effect.andThen(Scope.close(scope, Exit.void)),
      ),
    )
    yield* Effect.promise(() =>
      Bun.write(
        entry,
        `
        await Bun.write(${JSON.stringify(entered)}, "entered")
        while (!(await Bun.file(${JSON.stringify(release)}).exists())) await Bun.sleep(5)
        export default { id: "pending", async setup() {} }
      `,
      ),
    )
    const modules = yield* PluginModule.make().pipe(
      Effect.provideService(Scope.Scope, scope),
      Effect.provideService(Watcher.Service, {
        subscribe: () =>
          Deferred.succeed(started, undefined).pipe(
            Effect.andThen(Deferred.await(gate)),
            Effect.ensuring(Deferred.succeed(stopped, undefined)),
            Effect.as(Stream.never),
          ),
      }),
    )
    yield* modules.load({ type: "add", target: directory.path, options: {} }).pipe(Effect.forkIn(scope))
    yield* Deferred.await(started)
    yield* Effect.promise(() => Bun.file(entered).exists()).pipe(
      Effect.repeat({ until: (exists) => exists, schedule: Schedule.spaced("5 millis") }),
      Effect.timeout("2 seconds"),
    )
    yield* Scope.close(scope, Exit.void)
    expect(yield* Deferred.isDone(stopped)).toBe(true)
    yield* Effect.promise(() => Bun.write(release, "release"))
    // Let the uncancellable native import finish; Bun's test runner detects unhandled rejections.
    yield* Effect.promise(() => Bun.sleep(50))
  }),
)

it.live("loads plugins and their transitive dependencies against the host's Effect and @romacode/plugin instances", () =>
  Effect.gen(function* () {
    const directory = yield* tmpdirScoped()
    const pluginDir = path.join(directory.path, "plugin")
    const pluginEffectDir = path.join(pluginDir, "node_modules/effect")
    const hostEffectDir = path.dirname(Bun.resolveSync("effect/package.json", import.meta.dir))

    yield* Effect.promise(async () => {
      await cp(path.join(hostEffectDir, "dist"), path.join(pluginEffectDir, "dist"), {
        recursive: true,
        filter: (src) => !src.endsWith(".d.ts") && !src.endsWith(".map") && !/httpApi(?:Scalar|Swagger)\.js$/.test(src),
      })
      const pkg = { ...(await Bun.file(path.join(hostEffectDir, "package.json")).json()), version: "4.0.0-rc.111" }

      // Sabotage the plugin's own Effect copy with the version-skew failure modes so loading it would crash:
      // 1. Effect.log reading an incompatible fiber log-level property (crashing host logger with logLevel.toUpperCase)
      // 2. Effect.runPromise calling fiber.succeedWith on a host fiber
      // 3. Schema.withDecodingDefault / Schema.Int / Schema.isPattern / Schema.Trim using foreign parser sentinels
      const internalEffectPath = path.join(pluginEffectDir, "dist/internal/effect.js")
      const originalInternalEffect = await Bun.file(internalEffectPath).text()
      const logPattern =
        /const logLevel = level \?\? fiber\.(?:currentLogLevel|cache\.logLevel);\r?\n\s*if \(isLogLevelGreaterThan\(fiber\.(?:minimumLogLevel|cache\.minimumLogLevel), logLevel\)\) \{/
      const runPromisePattern = /const runPromiseExit = runPromiseExitWith\(context\);/
      expect(logPattern.test(originalInternalEffect)).toBe(true)
      expect(runPromisePattern.test(originalInternalEffect)).toBe(true)

      await writeFiles(pluginDir, {
        "node_modules/effect/package.json": JSON.stringify(pkg),
        "node_modules/effect/dist/internal/effect"#;

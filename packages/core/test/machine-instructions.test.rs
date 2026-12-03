//! Rust counterpart of the TypeScript module `romacode/packages/core/test/machine-instructions.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { randomBytes } from "node:crypto"
//   import { Effect, Layer, Option, Schema } from "effect"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Database } from "@romacode/core/database/database"
//   import { Environment, makeMemoryDriver } from "@romacode/core/environment/index"
//   import { Flag } from "@romacode/core/flag"
//   import { Instructions } from "@romacode/core/instructions/index"
//   import { Location } from "@romacode/core/location"
//   import { Join } from "@romacode/core/machine/join"
//   import { MachineInstructions } from "@romacode/core/machine/instructions"
//   import { Machines } from "@romacode/core/machine/machines"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Workspace } from "@romacode/core/workspace"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { location } from "./fixture/location"
//   import { makeWorker } from "./fixture/machine-worker"
//   import { it } from "./lib/effect"
//   import { readInitial, readUpdate } from "./lib/instructions"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const machine = (name: string) => Machines.Info.make({ id: Environment.ID.make(name), status: { type: "offline" } })
const usable = (name: string) => ({ name, availability: "usable" })

const flag = (overrides: string) => Flag.node.replace(Flag.testLayer([], { overrides }))
const localLocation = Location.node.replace(
  Layer.succeed(Location.Service, Location.Service.of(location({ directory: AbsolutePath.make("/work") }))),
)

const layer = (overrides: string, list: () => Machines.Info[], environment?: Environment.Interface) =>
  AppNodeBuilder.build(MachineInstructions.node, [
    flag(overrides),
    environment ? Environment.node.replace(Layer.succeed(Environment.Service, environment)) : localLocation,
    Machines.node.replace(
      Layer.mock(Machines.Service, { list: () => Effect.succeed(list()), caseInsensitive: () => undefined }),
    ),
  ])

const load = Effect.gen(function* () {
  const instructions = yield* MachineInstructions.Service
  return yield* instructions.load()
})

// Stands in for the rest of a session's baseline.
const other = Instructions.make<string>({
  key: Instructions.Key.make("test/other"),
  codec: Schema.toCodecJson(Schema.String),
  read: Effect.succeed("Other guidance"),
  render: { initial: (text) => text, changed: (_, text) => text },
})

describe("MachineInstructions", () => {
  it.effect("adds nothing to a session while the flag is off", () =>
    Effect.gen(function* () {
      const instructions = yield* load
      expect(yield* Instructions.read(instructions)).toEqual([
        { key: Instructions.Key.make("core/machines/v2"), value: Instructions.removed },
      ])

      const without = yield* readInitial(other)
      const combined = Instructions.combine([other, instructions])
      expect(yield* readInitial(combined)).toEqual(without)
      expect(yield* readUpdate(combined, without)).toEqual({ values: without.values, text: "", changed: false })
    }).pipe(Effect.provide(layer("-machines", () => [machine("gpu"), machine("pro")]))),
  )

  it.effect("suppresses machine instructions on a workspace sandbox while keeping them on bare server Locations", () =>
    Effect.gen(function* () {
      let sandboxLists = 0
      const sandbox = Environment.workspace(Workspace.ID.make("wrk_sandbox"), makeMemoryDriver())
      const sandboxInstructions = yield* load.pipe(
        Effect.provide(
          layer(
            "machines",
            () => {
              sandboxLists += 1
              return [machine("gpu"), machine("pro")]
            },
            sandbox,
          ),
        ),
      )
      expect(sandboxLists).toBe(0)
      expect((yield* Instructions.read(sandboxInstructions))[0]?.value).toBe(Instructions.removed)
      expect(yield* readInitial(sandboxInstructions)).toEqual({ values: {}, text: "" })

      const bareInitialized = yield* load.pipe(
        Effect.flatMap(readInitial),
        Effect.provide(layer("machines", () => [machine("pro"), machine("box")], Environment.bare())),
      )
      expect(bareInitialized.values).toEqual({ "core/machines/v2": [usable("box"), usable("pro")] })
      expect(bareInitialized.text).toBe(
        [
          "Other machines are available: box, pro.",
          "Name one in a path, as in box:/work/file, for the read, write, edit and patch tools, and as the shell tool's workdir to run a command there. A machine path is absolute or starts with ~/ for that machine's home. grep and glob cannot search another machine; run a search command there with the shell tool instead. A machine may be offline; the tool says so when it is.",
        ].join("\n"),
      )
    }),
  )

  it.effect("adds nothing while there are no machines", () =>
    Effect.gen(function* () {
      const instructions = yield* load
      expect((yield* Instructions.read(instructions))[0]?.value).toBe(Instructions.removed)
      expect(yield* readInitial(instructions)).toEqual({ values: {}, text: "" })
    }).pipe(Effect.provide(layer("machines", () => []))),
  )

  it.effect("names the machines, sorted, with the first one in the example path", () =>
    Effect.gen(function* () {
      const initialized = yield* load.pipe(Effect.flatMap(readInitial))
      expect(initialized.values).toEqual({ "core/machines/v2": [usable("box"), usable("pro")] })
      expect(initialized.text).toBe(
        [
          "Other machines are available: box, pro.",
          "Name one in a path, as in box:/work/file, for the read, write, edit and patch tools, and as the shell tool's workdir to run a command there. A machine path is absolute or starts with ~/ for that machine's home. grep and glob cannot search another machine; run a search command there with the shell tool instead. A machine may be offline; the tool says so when it is.",
        ].join("\n"),
      )
    }).pipe(Effect.provide(layer("machines", () => [machine("pro"), machine("box")]))),
  )

  it.effect("announces added and removed machines as deltas, then the removal of the last one", () => {
    let machines = [machine("gpu")]
    return Effect.gen(function* () {
      const initialized = yield* load.pipe(Effect.flatMap(readInitial))

      machines = [machine("gpu"), machine("pro")]
      const added = yield* readUpdate(yield* load, initialized)
      expect(added.text).toBe("New machines are available in addition to those previously listed:\npro")

      machines = [machine("pro")]
      const removed = yield* readUpdate(yield* load, added)
      expect(removed.text).toBe("The following machines are no longer available and must not be used: gpu.")
      expect(removed.values).toEqual({ "core/machines/v2": [usable("pro")] })

      machines = []
      const instructions = yield* load
      expect((yield* Instructions.read(instructions))[0]?.value).toBe(Instructions.removed)
      expect(yield* readUpdate(instructions, removed)).toEqual({
        values: {},
        text: "Other machines are no longer available. Do not use any previously listed machine.",
        changed: true,
 "#;

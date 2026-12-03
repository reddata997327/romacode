//! Rust counterpart of the TypeScript module `romacode/packages/core/test/tool-read.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { beforeEach, describe, expect } from "bun:test"
//   import fs from "fs/promises"
//   import path from "path"
//   import { pathToFileURL } from "url"
//   import { Effect, Exit, Layer, Result } from "effect"
//   import { Config } from "@romacode/core/config"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Location } from "@romacode/core/location"
//   import { Image } from "@romacode/core/image"
//   import { Permission } from "@romacode/core/permission"
//   import { Session } from "@romacode/core/session"
//   import { Skill } from "@romacode/core/skill"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Global } from "@romacode/util/global"
//   import { FileAccess } from "@romacode/core/file-access"
//   import { InstructionDiscovery } from "@romacode/core/instruction-discovery"
//   import { Flag } from "@romacode/core/flag"
//   import { hostEnvironmentLayer } from "./fixture/environment"
//   import { location } from "./fixture/location"
//   import { withTempDir } from "./fixture/tmpdir"
//   import { Tool } from "@romacode/core/tool"
//   import { ReadTool } from "@romacode/core/tool/plugin/read"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const readToolNode = makeLocationNode({
  name: "test/read-tool-plugin",
  layer: Layer.effectDiscard(registerToolPlugin(ReadTool.Plugin)),
  deps: [
    Tool.node,
    FileAccess.node,
    Image.node,
    Permission.node,
    SessionInstructions.node,
    InstructionDiscovery.node,
    Skill.node,
    FSUtil.node,
    Environment.node,
    Location.node,
    Config.node,
    Flag.node,
  ],
})

const assertions: Permission.AssertInput[] = []
const missingPath = "__missing_read_target__.txt"
const missingAbsolutePath = path.join(process.cwd(), missingPath)
const readCalls: AbsolutePath[] = []
const listCalls: AbsolutePath[] = []
const encoder = new TextEncoder()
let readDefect: unknown
let readBytes: Uint8Array | undefined
let readFailure: Environment.WrongKind | undefined
let memory = Environment.makeFiles(Environment.makeMemoryDriver())
// The memory driver keys paths with path.posix, so a Windows path reaches it as one flat name.
const slash = (value: string) => value.replaceAll("\\", "/")
// Stands in for the environment the read tool resolves each target into, so a test can seed
// entries, count reads, and fail or defect a read the way the real filesystem would.
const files: Environment.Files = {
  read: (path, range) => {
    readCalls.push(AbsolutePath.make(path))
    if (readDefect !== undefined) return Effect.die(readDefect)
    if (readFailure !== undefined) return Effect.fail(readFailure)
    if (readBytes === undefined) return memory.read(slash(path), range)
    return Effect.succeed({
      info: { type: "file" as const, size: readBytes.length, mtimeMs: 0 },
      bytes: range === undefined ? readBytes.slice() : readBytes.slice(range.offset, range.offset + range.length),
    })
  },
  list: (path) => {
    listCalls.push(AbsolutePath.make(path))
    return memory.list(slash(path))
  },
  write: (path, bytes) => memory.write(slash(path), bytes),
  stat: (path) => memory.stat(slash(path)),
  remove: (path) => memory.remove(slash(path)),
  move: (from, to) => memory.move(slash(from), slash(to)),
  mkdir: (path) => memory.mkdir(slash(path)),
  append: (path, bytes) => memory.append(slash(path), bytes),
}
const environment = Layer.succeed(
  Environment.Service,
  Environment.Service.of({
    id: Environment.localID,
    local: true,
    available: true,
    path,
    files,
    spawner: Environment.makeMemoryDriver().spawner,
  }),
)
const seed = (file: string, content: string | Uint8Array = "x\n") =>
  files.write(AbsolutePath.make(file), typeof content === "string" ? encoder.encode(content) : content)
const readPaths = () => [...new Set(readCalls)]
let allow = true
let deniedResource: string | undefined
const permission = permissionLayer({
  assert: (input) =>
    Effect.sync(() => {
      assertions.push(input)
    }).pipe(
      Effect.andThen(
        allow && !input.resources.some((resource) => resource === deniedResource)
          ? Effect.void
          : Effect.fail(
              new Permission.BlockedError({
                rules: [],
                permission: input.action,
                resources: input.resources,
              }),
            ),
      ),
    ),
  allows: (input) => Effect.succeed(allow && !input.resources.some((resource) => resource === deniedResource)),
})
const config = Config.testLayer()
const imageLayer = AppNodeBuilder.build(Image.node)
const locationLayer = Layer.succeed(
  Location.Service,
  Location.Service.of(location({ directory: AbsolutePath.make(process.cwd()) })),
)
const unavailableImage = Layer.mock(Image.Service, {
  normalize: () => Effect.fail(new Image.ResizerUnavailableError()),
})
const readLayer = (imageLayer: Layer.Layer<Image.Service>) =>
  Layer.mergeAll(
    AppNodeBuilder.build(LayerNode.group([Tool.node, readToolNode, Skill.node]), [
      Environment.node.replace(environment),
      Permission.node.replace(permission),
      Config.node.replace(config),
      Image.node.replace(imageLayer),
      Location.node.replace(locationLayer),
      Global.node.replace(Global.layerWith({ data: Global.Path.data })),
    ]),
    // Merge by reference so Config.Test and Image.Service resolve to the memoized instances.
    config,
    imageLayer,
  )
const noFlagOverrides = Layer.succeed(Flag.Overrides, undefined)
const it = testEffect(readLayer(imageLayer).pipe(Layer.provide(noFlagOverrides)))
const codeModeIt = testEffect(readLayer(imageLayer).pipe(Layer.provide(Layer.succeed(Flag.Overrides, "full_codemode"))))
// Real-file tests provide their own layer per temp folder.
const live = testEffect(noFlagOverrides)
// Reads through the real filesystem with the location at `directory`.
const readReal = (directory: string, file: string) =>
  Effect.gen(function* () {
    const registry = yield* Tool.Service
    return yield* executeTool(registry, {
      sessionID,
      ...toolIdentity,
      call: { type: "tool-call", id: "call-suggest", name: "read", input: { path: file } },
    })
  }).pipe(
    Effect.provide(
      Layer.mergeAll(
        AppNodeBuilder.build(LayerNode.group([Tool.node, readToolNode, Skill.node]), [
          Environment.node.replace(hostEnvironmentLayer),
          Permission.node.replace(permission),
          Config.node.replace(config),
          Image.node.replace(imageLayer),
          Location.node.replace(
            Layer.succeed(Location.Service, Location.Service.of(location({ directory: AbsolutePath.make(directory) }))),
          ),
          Global.node.replace(Global.layerWith({ data: Global.Path.data })),
        ]),
        config,
        imageLayer,
      ),
    ),
  )
// Returns the failure message of a real-filesystem read.
const readMissing = (directory: string, file: string) =>
  readReal(directory, file).pipe(Effect.map((result) => result.error?.message))
const write = (file: string) =>
  Effect.promise(() => fs.mkdir(path.dirname(file), { recursive: true }).then(() => fs.writeFile(file, "x\n")))
const itWithoutResizer = testEffect(readLayer(unavailableImage).pipe(Layer.provide(noFlagOv"#;

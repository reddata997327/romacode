//! Rust counterpart of the TypeScript module `romacode/packages/core/test/tool-patch.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import fs from "fs/promises"
//   import path from "path"
//   import { describe, expect } from "bun:test"
//   import { Effect, Exit, Layer } from "effect"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Environment } from "@romacode/core/environment/index"
//   import { Config } from "@romacode/core/config"
//   import { Flag } from "@romacode/core/flag"
//   import { Formatter } from "@romacode/core/formatter"
//   import { FileMutation } from "@romacode/core/file-mutation"
//   import { Location } from "@romacode/core/location"
//   import { FileAccess } from "@romacode/core/file-access"
//   import { Permission } from "@romacode/core/permission"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Session } from "@romacode/core/session"
//   import { Tool } from "@romacode/core/tool"
//   import { PatchTool } from "@romacode/core/tool/plugin/patch"
//   import { transformEnvironmentFiles } from "./fixture/environment"
//   import { location } from "./fixture/location"
//   import { tmpdir, withTempDir } from "./fixture/tmpdir"
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { testEffect } from "./lib/effect"
//   import { permissionLayer } from "./lib/permission"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const patchToolNode = makeLocationNode({
  name: "test/patch-tool-plugin",
  layer: Layer.effectDiscard(registerToolPlugin(PatchTool.Plugin)),
  deps: [
    Tool.node,
    FileAccess.node,
    FileMutation.node,
    Environment.node,
    Formatter.node,
    Location.node,
    Permission.node,
    Config.node,
    Flag.node,
  ],
})

const sessionID = Session.ID.make("ses_patch_tool_test")
const assertions: Permission.AssertInput[] = []
let denyAction: string | undefined
let failRemoveTarget: string | undefined
let failRemoveErrorTarget: string | undefined
let failWriteTarget: string | undefined
let readsBeforeEditApproval = 0
let editApproved = false
let afterEditApproval = (): Effect.Effect<void> => Effect.void
let formatFile = (_target: string): Effect.Effect<boolean> => Effect.succeed(false)

const permission = permissionLayer({
  assert: (input) =>
    Effect.sync(() => {
      assertions.push(input)
      if (input.action === "edit") editApproved = true
    }).pipe(
      Effect.andThen(input.action === "edit" ? Effect.suspend(afterEditApproval) : Effect.void),
      Effect.andThen(
        input.action === denyAction
          ? Effect.fail(
              new Permission.BlockedError({
                rules: [],
                permission: input.action,
                resources: input.resources,
              }),
            )
          : Effect.void,
      ),
    ),
})

const formatter = Layer.mock(Formatter.Service, {
  file: (target) => formatFile(target.absolute),
})

const reset = () => {
  assertions.length = 0
  denyAction = undefined
  failRemoveTarget = undefined
  failRemoveErrorTarget = undefined
  failWriteTarget = undefined
  readsBeforeEditApproval = 0
  editApproved = false
  afterEditApproval = () => Effect.void
  formatFile = () => Effect.succeed(false)
}

const withTool = <A, E, R>(
  directory: string,
  body: (registry: Tool.Interface) => Effect.Effect<A, E, R>,
  projectDirectory = directory,
) => {
  const activeLocation = Layer.succeed(
    Location.Service,
    Location.Service.of(
      location({ directory: AbsolutePath.make(directory) }, { projectDirectory: AbsolutePath.make(projectDirectory) }),
    ),
  )
  return Effect.gen(function* () {
    return yield* body(yield* Tool.Service)
  }).pipe(
    Effect.provide(
      AppNodeBuilder.build(LayerNode.group([Tool.node, FileAccess.node, FileMutation.node, patchToolNode]), [
        Environment.node.replace(
          transformEnvironmentFiles((files) => ({
            read: (target, range) =>
              Effect.sync(() => {
                if (!editApproved) readsBeforeEditApproval++
              }).pipe(Effect.andThen(files.read(target, range))),
            remove: (target) => {
              if (failRemoveTarget && path.basename(target) === failRemoveTarget)
                return Effect.die("forced remove failure")
              if (failRemoveErrorTarget && path.basename(target) === failRemoveErrorTarget)
                return Effect.fail(new Environment.Failed({ path: target, cause: new Error("forced remove failure") }))
              return files.remove(target)
            },
            write: (target, content) => {
              if (failWriteTarget && path.basename(target) === failWriteTarget)
                return Effect.fail(new Environment.Failed({ path: target, cause: new Error("forced write failure") }))
              return files.write(target, content)
            },
          })),
        ),
        Location.node.replace(activeLocation),
        Formatter.node.replace(formatter),
        Permission.node.replace(permission),
        Config.node.replace(Config.testLayer()),
      ]),
    ),
  )
}

const call = (patchText: string, id = "call-patch") => ({
  sessionID,
  ...toolIdentity,
  call: { type: "tool-call" as const, id, name: "patch", input: { patchText } },
})

const exists = (target: string) =>
  Effect.promise(() =>
    fs.stat(target).then(
      () => true,
      () => false,
    ),
  )
const it = testEffect(Layer.succeed(Flag.Overrides, undefined))
const withTempTool = <A, E, R>(body: (directory: string, registry: Tool.Interface) => Effect.Effect<A, E, R>) =>
  withTempDir((tmp) => {
    reset()
    return withTool(tmp.path, (registry) => body(tmp.path, registry))
  })

describe("PatchTool", () => {
  it.live("registers and sequentially applies add, update, and delete hunks", () =>
    withTempDir((tmp) => {
      reset()
      const update = path.join(tmp.path, "update.txt")
      const remove = path.join(tmp.path, "remove.txt")
      return Effect.promise(() =>
        Promise.all([fs.writeFile(update, "before\n"), fs.writeFile(remove, "remove\n")]),
      ).pipe(
        Effect.andThen(
          withTool(tmp.path, (registry) =>
            Effect.gen(function* () {
              const definitions = yield* toolDefinitions(registry)
              expect(definitions.map((tool) => tool.name)).toEqual(["patch", "execute"])
              expect(definitions[0]?.outputSchema).toEqual({ type: "object", additionalProperties: false })
              expect(definitions[0]?.freeform).toEqual({
                type: "lark",
                grammar: expect.stringContaining('"*** Begin Patch"'),
              })
              const settled = yield* executeTool(
                registry,
                call(
                  "*** Begin Patch\n*** Add File: nested/new.txt\n+created\n*** Update File: update.txt\n@@\n-before\n+after\n*** Delete File: remove.txt\n*** End Patch",
                ),
              )
              expect(settled.status).toBe("completed")
              if (settled.status !== "completed") return
              expect(settled.content).toEqual([
                {
                  type: "text",
                  text: "Success. Updated the following files:\nA nested/new.txt\nM update.txt\nD remove.txt",
                },
              ])
              const modelText = settled.content?.[0]?.type === "text" ? settled.content[0].text : ""
              if (process.pla"#;

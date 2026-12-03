//! Rust counterpart of the TypeScript module `romacode/packages/core/test/file-write.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import fsSync from "fs"
//   import fs from "fs/promises"
//   import path from "path"
//   import { describe, expect } from "bun:test"
//   import { Context, Deferred, Effect, Fiber, Layer } from "effect"
//   import { Environment } from "@romacode/core/environment/index"
//   import { Environments } from "@romacode/core/environment/environments"
//   import type { FileAccess } from "@romacode/core/file-access"
//   import { FileWrite } from "@romacode/core/file-write"
//   import { Flag } from "@romacode/core/flag"
//   import { Formatter } from "@romacode/core/formatter"
//   import { Location } from "@romacode/core/location"
//   import { Permission } from "@romacode/core/permission"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Agent } from "@romacode/schema/agent"
//   import { Session } from "@romacode/schema/session"
//   import { SessionMessage } from "@romacode/schema/session-message"
//   import { Tool } from "@romacode/schema/tool"
//   import { Node } from "@romacode/util/effect/app-node"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { type EnvironmentFilesTransform, transformEnvironmentFiles } from "./fixture/environment"
//   import { location } from "./fixture/location"
//   import { withTempDir } from "./fixture/tmpdir"
//   import { it } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const invocation: FileAccess.Invocation = {
  sessionID: Session.ID.make("ses_file_write_test"),
  agent: Agent.ID.make("build"),
  messageID: SessionMessage.ID.make("msg_file_write_test"),
  id: Tool.CallID.make("call-file-write"),
}

// Reach approval synchronously in the unlocked case, rather than depending on filesystem promise timing.
const synchronousReads: EnvironmentFilesTransform = () => ({
  read: (target, range) =>
    Effect.sync(() => {
      const bytes = fsSync.readFileSync(target)
      const offset = range?.offset ?? 0
      return {
        info: { type: "file" as const, size: bytes.length, mtimeMs: 0 },
        bytes: range ? bytes.subarray(offset, offset + range.length) : bytes,
      }
    }),
})

describe("FileWrite", () => {
  it.live("serializes approvals across Locations and releases the lock on interruption", () =>
    withTempDir((tmp) =>
      Effect.scoped(
        Effect.gen(function* () {
          const target = path.join(tmp.path, "shared.txt")
          yield* Effect.promise(() => fs.writeFile(target, "before"))
          const firstApproval = yield* Deferred.make<void>()
          const secondApproval = yield* Deferred.make<void>()
          const assertions: Permission.AssertInput[] = []
          const memoMap = yield* Layer.makeMemoMap
          const scope = yield* Effect.scope
          const buildWrite = (assert: Permission.Interface["assert"], transformFiles?: EnvironmentFilesTransform) =>
            Layer.buildWithMemoMap(
              LayerNode.compile(FileWrite.node, {
                shared: Node.tags.values.global,
                replacements: [
                  Environment.node.replace(transformEnvironmentFiles(transformFiles)),
                  Environments.node.mock({}),
                  Flag.node.replace(Flag.testLayer()),
                  Location.node.replace(
                    Layer.succeed(
                      Location.Service,
                      Location.Service.of(location({ directory: AbsolutePath.make(tmp.path) })),
                    ),
                  ),
                  Permission.node.replace(permissionLayer({ assert })),
                  Formatter.node.mock({ file: () => Effect.succeed(false) }),
                ],
              }),
              memoMap,
              scope,
            ).pipe(Effect.map((context) => Context.get(context, FileWrite.Service)))

          const firstWrite = yield* buildWrite((input) =>
            Effect.sync(() => assertions.push(input)).pipe(
              Effect.andThen(Deferred.succeed(firstApproval, undefined)),
              Effect.andThen(Effect.never),
            ),
          )
          const secondWrite = yield* buildWrite(
            (input) =>
              Effect.sync(() => assertions.push(input)).pipe(
                Effect.andThen(Deferred.succeed(secondApproval, undefined)),
              ),
            synchronousReads,
          )
          expect(firstWrite).not.toBe(secondWrite)

          const first = yield* firstWrite.write({ path: "shared.txt", content: "first" }, invocation).pipe(
            Effect.forkScoped,
          )
          yield* Deferred.await(firstApproval)
          const second = yield* secondWrite.write({ path: "shared.txt", content: "second" }, invocation).pipe(
            Effect.forkScoped,
          )
          yield* Effect.yieldNow
          expect(yield* Deferred.isDone(secondApproval)).toBe(false)

          yield* Fiber.interrupt(first)
          yield* Deferred.await(secondApproval)
          yield* Fiber.join(second)
          expect(assertions).toHaveLength(2)
          expect(assertions[1]?.metadata).toMatchObject({
            files: [{ file: "shared.txt", patch: expect.stringMatching(/-before[\s\S]*\+second/) }],
          })
          expect(yield* Effect.promise(() => fs.readFile(target, "utf8"))).toBe("second")
        }),
      ),
    ),
  )
})"#;

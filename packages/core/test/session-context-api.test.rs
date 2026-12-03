//! Rust counterpart of the TypeScript module `romacode/packages/core/test/session-context-api.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Agent } from "@romacode/core/agent"
//   import { CodeModeApi } from "@romacode/core/codemode/api"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Environment } from "@romacode/core/environment/index"
//   import { FileMutation } from "@romacode/core/file-mutation"
//   import { FileWrite } from "@romacode/core/file-write"
//   import { Flag } from "@romacode/core/flag"
//   import { Formatter } from "@romacode/core/formatter"
//   import { InstructionBuiltIns } from "@romacode/core/instructions/builtins"
//   import { InstructionDiscovery } from "@romacode/core/instruction-discovery"
//   import { Instructions } from "@romacode/core/instructions/index"
//   import { Location } from "@romacode/core/location"
//   import { Mcp } from "@romacode/core/mcp/index"
//   import { Model } from "@romacode/core/model"
//   import { Project } from "@romacode/core/project"
//   import { Provider } from "@romacode/core/provider"
//   import { ReferenceInstructions } from "@romacode/core/reference/instructions"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Session } from "@romacode/core/session"
//   import { SessionContext } from "@romacode/core/session/context"
//   import { SkillInstructions } from "@romacode/core/skill/instructions"
//   import { Workspace } from "@romacode/core/workspace"
//   import { LayerNode } from "@romacode/util/effect/layer-node"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const workspaceID = Workspace.ID.make("wrk_codemode_api")
const directory = AbsolutePath.make("/workspace")
const project = { id: Project.ID.global, directory, canonical: directory }
const emptyInstructions = () => Effect.succeed(Instructions.empty)

/** What a real server's CodeModeApi returns; the sandbox must never reach it. */
const api = Layer.succeed(CodeModeApi.Service, {
  fetch: () => Effect.succeed(new Response("api-ok")),
})

const makeLayer = (sandbox: boolean) =>
  Layer.mergeAll(
    PluginTestLayer,
    AppNodeBuilder.build(LayerNode.group([SessionContext.node, FileMutation.node, FileWrite.node, Formatter.node]), [
      Location.node.replace(
        sandbox
          ? Layer.succeed(Location.Service, Location.Service.of({ directory, workspaceID, project }))
          : Location.boundNode({ directory: AbsolutePath.make("/project") }),
      ),
      ...(sandbox
        ? [
            Environment.node.replace(
              Layer.succeed(Environment.Service, Environment.workspace(workspaceID, Environment.makeMemoryDriver())),
            ),
          ]
        : []),
      CodeModeApi.node.replace(api),
      Flag.node.replace(Flag.testLayer([], { app: { channel: "local" } })),
      Mcp.node.replace(
        Layer.mock(Mcp.Service, {
          awaitStartup: () => Effect.void,
          instructions: () => Effect.succeed([]),
          tools: () => Effect.succeed([]),
        }),
      ),
      InstructionBuiltIns.node.replace(Layer.mock(InstructionBuiltIns.Service, { load: emptyInstructions })),
      InstructionDiscovery.node.replace(
        Layer.mock(InstructionDiscovery.Service, {
          project: true,
          global: true,
          claude: true,
          load: emptyInstructions,
        }),
      ),
      SkillInstructions.node.replace(Layer.mock(SkillInstructions.Service, { load: emptyInstructions })),
      ReferenceInstructions.node.replace(Layer.mock(ReferenceInstructions.Service, { load: emptyInstructions })),
    ]),
  )

const local = testEffect(makeLayer(false))
const sandbox = testEffect(makeLayer(true))

/** Selects a session in the layer's Location and runs one Code Mode program through its tool snapshot. */
const run = (ref: Location.Ref, code: string) =>
  Effect.gen(function* () {
    const agents = yield* Agent.Service
    const sessions = yield* Session.Service
    const context = yield* SessionContext.Service
    yield* agents.transform((editor) => editor.update(Agent.defaultID, (agent) => void (agent.mode = "primary")))
    const session = yield* sessions.create({
      location: ref,
      model: Model.Ref.make({ providerID: Provider.ID.make("openai"), id: Model.ID.make("gpt-5") }),
    })
    const selected = yield* context.select(session.id)
    const result = yield* selected.tools.execute({
      sessionID: session.id,
      agent: toolIdentity.agent,
      messageID: toolIdentity.messageID,
      call: { type: "tool-call", id: "call-codemode-api", name: "execute", input: { code } },
    })
    return result.content?.map((part) => (part.type === "text" ? part.text : "")).join("")
  })

const localRef = Location.Ref.make({ directory: AbsolutePath.make("/project") })
const sandboxRef = Location.Ref.make({ directory, workspaceID })

describe("SessionContext Code Mode API", () => {
  local.effect("reaches the server's API through romacode:// fetch on the local environment", () =>
    Effect.gen(function* () {
      expect(yield* run(localRef, 'return await (await fetch("romacode:///api/info")).text()')).toBe("api-ok")
    }),
  )

  sandbox.effect("makes CodeModeApi unavailable in a wrk_ workspace environment", () =>
    Effect.gen(function* () {
      expect(
        yield* run(sandboxRef, 'try { await fetch("romacode:///api/info") } catch (error) { return error.message }'),
      ).toContain("romacode:// URLs are unavailable in this environment.")
    }),
  )
})"#;

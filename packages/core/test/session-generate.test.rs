//! Rust counterpart of the TypeScript module `romacode/packages/core/test/session-generate.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import {
//   import { OpenAIChat } from "@romacode/ai/protocols"
//   import { TestAI, TestLLM } from "@romacode/ai/testing"
//   import type { StreamOptions } from "@romacode/ai/route"
//   import { Agent } from "@romacode/core/agent"
//   import { Database } from "@romacode/core/database/database"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { aiClient } from "@romacode/core/effect/app-node-platform"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Bus } from "@romacode/core/bus"
//   import { Event } from "@romacode/schema/event"
//   import { EventTable } from "@romacode/core/event/sql"
//   import { InstructionDiscovery } from "@romacode/core/instruction-discovery"
//   import { Instance } from "@romacode/core/instance/service"
//   import { Instructions } from "@romacode/core/instructions/index"
//   import { InstructionBuiltIns } from "@romacode/core/instructions/builtins"
//   import { Location } from "@romacode/core/location"
//   import { McpInstructions } from "@romacode/core/mcp/instructions"
//   import { ID } from "@romacode/core/model"
//   import { Project } from "@romacode/core/project"
//   import { Provider } from "@romacode/core/provider"
//   import { ReferenceInstructions } from "@romacode/core/reference/instructions"
//   import { AbsolutePath } from "@romacode/core/schema"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const requests: LLMRequest[] = []
const options: Array<StreamOptions | undefined> = []
let instruction: string | Instructions.Unavailable = "Initial context"
const sessionID = SessionSchema.ID.make("ses_generate_test")

const model = LanguageModel.make({ id: "generate-model", provider: "test", route: OpenAIChat.route })
const client = TestAI.layer({
  stream: () => Stream.die(new Error("unused")),
  generate: (request, requestOptions) =>
    Effect.sync(() => {
      requests.push(request)
      options.push(requestOptions)
      return {
        message: new AssistantMessage({ role: "assistant", content: [{ type: "text", text: "Transient answer" }] }),
        usage: new Usage({
          inputTokens: 100,
          outputTokens: 10,
          nonCachedInputTokens: 60,
          cacheReadInputTokens: 30,
          cacheWriteInputTokens: 10,
        }),
        finish: { reason: "stop" as const },
      }
    }),
})
const models = Layer.mock(SessionRunnerModel.Service)({
  select: (session) => Effect.fail(new SessionRunnerModel.ModelNotSelectedError({ sessionID: session.id })),
  resolve: () =>
    Effect.succeed(
      SessionRunnerModel.resolved(model, {
        capabilities: { tools: true, input: ["text", "image"], output: ["text"] },
        cost: [
          {
            input: Money.USDPerMillionTokens.make(1),
            output: Money.USDPerMillionTokens.make(2),
            cache: { read: Money.USDPerMillionTokens.make(0.1), write: Money.USDPerMillionTokens.make(0.5) },
          },
        ],
        limit: { context: 200_000, output: 32_000 },
      }),
    ),
})
const builtins = Layer.mock(InstructionBuiltIns.Service, {
  load: () =>
    Effect.succeed(
      Instructions.make({
        key: Instructions.Key.make("test/context"),
        codec: Schema.toCodecJson(Schema.String),
        read: Effect.sync(() => instruction),
        render: {
          initial: String,
          changed: (_previous, current) => current,
        },
      }),
    ),
})
const discovery = Layer.mock(InstructionDiscovery.Service, {
  project: true,
  global: true,
  claude: true,
  load: () => Effect.succeed(Instructions.empty),
})
const skills = Layer.mock(SkillInstructions.Service, { load: () => Effect.succeed(Instructions.empty) })
const references = Layer.mock(ReferenceInstructions.Service, { load: () => Effect.succeed(Instructions.empty) })
const mcp = Layer.mock(McpInstructions.Service, { load: () => Effect.succeed(Instructions.empty) })
const tools = Layer.mock(Tool.Service, {
  snapshot: () =>
    Effect.succeed({
      codeModeCatalog: {
        tools: [
          {
            type: "tool",
            name: "captured.lookup",
            description: "Captured Code Mode catalog",
            signature: "tools.captured.lookup(): Promise<string>",
          },
        ],
      },
      definitions: [ToolDefinition.make({ name: "lookup", description: "Lookup", inputSchema: { type: "object" } })],
      execute: () => Effect.die(new Error("unused")),
    }),
  transform: () => Effect.die(new Error("unused")),
})

const it = testEffect(
  AppNodeBuilder.build(
    LayerNode.group([
      Database.node,
      Bus.node,
      Project.node,
      SessionProjector.node,
      SessionStore.node,
      Agent.node,
      InstructionBuiltIns.node,
      SessionContext.node,
      PluginHooks.node,
      aiClient,
    ]),
    [
      Bus.node.replace(Bus.configured({ persist: true })),
      aiClient.replace(client),
      SessionRunnerModel.node.replace(models),
      InstructionBuiltIns.node.replace(builtins),
      InstructionDiscovery.node.replace(discovery),
      SkillInstructions.node.replace(skills),
      ReferenceInstructions.node.replace(references),
      McpInstructions.node.replace(mcp),
      PluginSupervisor.node.replace(Layer.empty),
      Tool.node.replace(tools),
      Location.node.replace(Location.boundNode({ directory: AbsolutePath.make("/project") })),
    ],
  ),
)

// Session history generation must leave untouched; usage accounting is checked separately.
const durableState = (db: Database.Interface["db"], sessionID: SessionSchema.ID) =>
  Effect.all({
    messages: db
      .select()
      .from(SessionMessageTable)
      .where(eq(SessionMessageTable.session_id, sessionID))
      .orderBy(asc(SessionMessageTable.seq))
      .all()
      .pipe(Effect.orDie),
    pending: db
      .select()
      .from(SessionInboxTable)
      .where(eq(SessionInboxTable.session_id, sessionID))
      .orderBy(asc(SessionInboxTable.enqueued_seq))
      .all()
      .pipe(Effect.orDie),
    instructions: db
      .select()
      .from(InstructionStateTable)
      .where(eq(InstructionStateTable.session_id, sessionID))
      .get()
      .pipe(Effect.orDie),
    blobs: db.select().from(InstructionBlobTable).orderBy(asc(InstructionBlobTable.hash)).all().pipe(Effect.orDie),
  })

const usageState = (db: Database.Interface["db"], sessionID: SessionSchema.ID) =>
  Effect.all({
    sequence: Bus.latestSequence(db, sessionID),
    events: db
      .select()
      .from(EventTable)
      .where(eq(EventTable.aggregate_id, sessionID))
      .orderBy(asc(EventTable.seq))
      .all()
      .pipe(Effect.orDie),
    session: db.select().from(SessionTable).where(eq(SessionTable.id, sessionID)).get().pipe(Effect.orDie),
  })

const recordedUsage = (
  before: Effect.Success<ReturnType<typeof usageState>>,
  after: Effect.Success<ReturnType<typeof usageState>>,
) => after.events.slice(before.events.length).map((event) => ({ type: event.type, data: event.data }))

const userTexts = (request: LLMRequest) =>
  request.messages.flatMap((message) =>
    message.role === "user"
      ? message.content.flatMap((content) => (content.type === "text" ? [content.text] : []))
      : [],
  )

const setup = Effect.gen(function* () {
  const { db } = yield* Database.Service
  const bus = yield* Bus.Service
  const agents = yield* Agent.Service
  const projects = yield* Project.Service
  const instructionBuiltIns = yield* I"#;

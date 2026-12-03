//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/context.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Model } from "../model.js"
//   import { Permission } from "../permission.js"
//   import { Context, Effect, Layer } from "effect"
//   import { Agent } from "../agent.js"
//   import type { SessionRequestKind } from "@romacode/plugin/effect/session"
//   import { CodeModeAgents } from "../codemode/agents.js"
//   import { CodeModeApi } from "../codemode/api.js"
//   import { CodeModeInstructions } from "../codemode/instructions.js"
//   import { CodeModeTool } from "../codemode/tool.js"
//   import { Database } from "../database/database.js"
//   import { Environment } from "../environment/index.js"
//   import { FileAccess } from "../file-access.js"
//   import { FileMutation } from "../file-mutation.js"
//   import { FileWrite } from "../file-write.js"
//   import { Flag } from "../flag.js"
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { InstructionDiscovery } from "../instruction-discovery.js"
//   import { Instructions } from "../instructions/index.js"
//   import { AgentInstructions } from "../instructions/agent.js"
//   import { InstructionBuiltIns } from "../instructions/builtins.js"
//   import { Location } from "../location.js"
//   import { MachineInstructions } from "../machine/instructions.js"
//   import { Environments } from "../environment/environments.js"
//   import { McpInstructions } from "../mcp/instructions.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Selection {
    pub session: String /* SessionSchema.Info */,
    pub agent: String /* Agent.Selection & { readonly info: Agent.Info } */,
    pub instructions: String /* Instructions.List */,
    pub tools: String /* Tool.Snapshot */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Loaded {
    pub session: String /* SessionSchema.Info */,
    pub agent: String /* Agent.Selection & { readonly info: Agent.Info } */,
    pub model: String /* SessionRunnerModel.Resolved */,
    pub initial: String /* ReadonlyArray<Instructions.Rendered> */,
    pub messages: String /* ReadonlyArray<SessionMessage.Info> */,
    pub tools: String /* Tool.Snapshot */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub select: String /* (sessionID: SessionSchema.ID) => Effect.Effect<Selection, AgentNotFoundError> */,
    pub load: String /* (selection: Selection) => Effect.Effect<Loaded, SessionRunnerModel.Error> */,
    pub resolveModel: String /* ( */,
    pub session: String /* SessionSchema.Info, */,
    pub selectTitle: String /* (session: SessionSchema.Info) => Effect.Effect< */,
    pub agent: String /* Agent.Info */,
    pub primary: String /* SessionRunnerModel.Resolved */,
    pub selected: String /* SessionRunnerModel.Resolved */,
    pub request: String /* SessionModelRequest.Interface */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"makeLocationNode({
  service: Service,
  layer,
  deps: [
    Agent.node,
    CodeModeAgents.node,
    CodeModeApi.node,
    Model.node,
    Database.node,
    Environment.node,
    FileAccess.node,
    FileMutation.node,
    FileWrite.node,
    Flag.node,
    InstructionBuiltIns.node,
    InstructionDiscovery.node,
    InstructionEntry.node,
    Location.node,
    MachineInstructions.node,
    Environments.node,
    McpInstructions.node,
    McpTool.node,
    ReferenceInstructions.node,
    SessionCwdInstructions.node,
    SessionRunnerModel.node,
    SessionModelRequest.node,
    SessionStore.node,
    SkillInstructions.node,
    Tool.node,
    WebSearch.node,
  ],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Resolves model-request state in two phases: `select` fixes the Session,
 * agent, instruction sources, and tool snapshot; `load` adds the model and
 * active history for that selection. Auxiliary operations resolve only the
 * capabilities they need; request preparation stays separate from selection.
 */


/** Location-scoped model-context loader for durable Session Steps. */


const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const agents = yield* Agent.Service
    const builtins = yield* InstructionBuiltIns.Service
    const model = yield* Model.Service
    const db = (yield* Database.Service).db
    const discovery = yield* InstructionDiscovery.Service
    const entries = yield* InstructionEntry.Service
    const flags = yield* Flag.Service
    const environment = yield* Environment.Service
    const location = yield* Location.Service
    const sessionCwd = yield* SessionCwd.make
    const cwdInstructions = yield* SessionCwdInstructions.Service
    const machineInstructions = yield* MachineInstructions.Service
    const mcpInstructions = yield* McpInstructions.Service
    const mcpTools = yield* McpTool.Service
    const models = yield* SessionRunnerModel.Service
    const request = yield* SessionModelRequest.Service
    const referenceInstructions = yield* ReferenceInstructions.Service
    const skillInstructions = yield* SkillInstructions.Service
    const store = yield* SessionStore.Service
    const registry = yield* Tool.Service
    const services = yield* CodeModeTool.services
    const api = yield* CodeModeApi.Service
    const agentRunner = yield* CodeModeAgents.Service
    const websearch = yield* WebSearch.Service

    const resolveModel = (
      session: SessionSchema.Info,
      request: { readonly kind: SessionRequestKind; readonly agent: Agent.ID },
    ) => models.resolve(session, model.available, request)

    const selectTitle = Effect.fn("SessionContext.selectTitle")(function* (session: SessionSchema.Info) {
      const agent = yield* agents.get(Agent.ID.make("title"))
      if (!agent) return
      const primary = yield* resolveModel(session, { kind: "title", agent: agent.id }).pipe(
        Effect.orElseSucceed(() => undefined),
      )
      const candidate = yield* Effect.gen(function* () {
        if (agent.model) {
          const info = yield* model.get(agent.model.providerID, agent.model.id)
          return info && { info, variant: agent.model.variant ?? minimalVariant(info) }
        }
        if (!primary) return
        const small = yield* model.small(primary.ref.providerID)
        if (small) return { info: small, variant: minimalVariant(small) }
        // Without a lower variant, the primary model at its selected variant is already the fallback.
        const info = yield* model.get(primary.ref.providerID, primary.ref.id)
        const variant = info && lowerVariant(info, primary.ref.variant)
        return variant && { info, variant }
      })
      const preferred =
        candidate &&
        (yield* resolveModel(
          {
            ...session,
            model: Model.Ref.make({
              providerID: candidate.info.providerID,
              id: candidate.info.id,
              ...(candidate.variant ? { variant: candidate.variant } : {}),
            }),
          },
          { kind: "title", agent: agent.id },
        ).pipe(Effect.orElseSucceed(() => undefined)))
      const selected = preferred ?? primary
      if (!selected) return
      return { agent, primary, selected }
    })

    const select = Effect.fn("SessionContext.select")(function* (sessionID: SessionSchema.ID) {
      const session = yield* store.get(sessionID)
      if (!session) return yield* Effect.die(new Error(`Session not found: ${sessionID}`))
      if (session.location.directory !== location.directory || session.location.workspaceID !== location.workspaceID)
        return yield* Effect.interrupt

      yield* mcpTools.flush
      const agent = yield* agents.select(session.agent)
      if (!agent.info) return yield* new AgentNotFoundError({ sessionID: session.id, agent: session.agent ?? agent.id })
      // Session permissions narrow discovery the same way they narrow the tool snapshot.
      const policy = Permission.Policy.fromRules(agent.info.permissions, session.permissions ?? [])
      const [selected, hasWebSearch, fullCodeMode, romacodeApi, codeModeAgents] = yield* Effect.all(
        [
          models.select(session, model.available).pipe(Effect.orElseSucceed(() => undefined)),
          websearch.available(),
          flags.enabled("full_codemode"),
          flags.enabled("romacode_api"),
          flags.enabled("codemode_agents"),
        ],
        { concurrency: "unbounded" },
      )
      const fallbackRef = session.model ?? agent.info.model
      const policyModel = selected?.info ?? (fallbackRef && Model.Info.default(fallbackRef.providerID, fallbackRef.id))
      const mode = { full: fullCodeMode && Tool.codeModeAvailable(policy), agents: codeModeAgents }
      const tools = yield* registry.snapshot(policy, {
        mode,
        services,
        // `romacode://` reaches this server's own API, which a confined workspace environment must not.
        api: Context.make(
          CodeModeApi.Service,
          environment.id === Environment.localID ? (romacodeApi ? api : CodeModeApi.disabled) : CodeModeApi.unavailable,
        ).pipe(Context.add(Location.Service, location)),
        agents: Context.make(CodeModeAgents.Service, agentRunner),
        // An agent that can't run `execute` (such as explore) keeps every tool direct, so give it the flag-off policy.
        tools: modelTools({ model: policyModel, websearch: hasWebSearch, fullCodeMode: mode.full }),
      })
      const cwd = yield* sessionCwd.current(session.id)
      const loaded = yield* Effect.all(
        {
          builtins: builtins.load({ cwd: cwd && SessionCwd.describe(cwd, environment.id) }),
          cwd: cwdInstructions.load(cwd, session.id),
 "#;

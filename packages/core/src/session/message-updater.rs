//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/message-updater.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { castDraft, produce, type WritableDraft } from "immer"
//   import { DateTime, Effect, Match, pipe, Schema } from "effect"
//   import { SessionEvent } from "./event.js"
//   import { SessionMessage } from "./message.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Adapter {
    pub getAgent: String /* () => Effect.Effect<SessionMessage.AgentSelected["agent"] | undefined> */,
    pub getModel: String /* () => Effect.Effect<SessionMessage.ModelSelected["model"] | undefined> */,
    pub getLocation: String /* () => Effect.Effect<SessionMessage.LocationSwitched["previous"]> */,
    pub getCurrentAssistant: String /* () => Effect.Effect<SessionMessage.Assistant | undefined> */,
    pub getAssistant: String /* (messageID: SessionMessage.ID) => Effect.Effect<SessionMessage.Assistant | undefined> */,
    pub getShell: String /* (shellID: SessionMessage.Shell["shellID"]) => Effect.Effect<SessionMessage.Shell | undefined> */,
    pub getCompaction: String /* () => Effect.Effect<SessionMessage.Compaction | undefined> */,
    pub updateAssistant: String /* (assistant: SessionMessage.Assistant) => Effect.Effect<void> */,
    pub appendAssistantPart: String /* ( */,
    pub messageID: String /* SessionMessage.ID, */,
    pub part: String /* SessionMessage.AssistantContent, */,
    pub updateAssistantPart: String /* <T extends SessionMessage.AssistantContent["type"]>( */,
    pub match: String /* { */,
    pub type: T,
    pub callID: Option<String>,
    pub incompleteReasoning: Option<bool>,
    pub recipe: String /* (draft: WritableDraft<Extract<SessionMessage.AssistantContent, { readonly type: T }>>) => void, */,
    pub replaceAssistantParts: String /* ( */,
    pub parts: String /* ReadonlyArray<SessionMessage.AssistantContent>, */,
    pub updateShell: String /* (shell: SessionMessage.Shell) => Effect.Effect<void> */,
    pub updateCompaction: String /* (compaction: SessionMessage.Compaction) => Effect.Effect<void> */,
    pub appendMessage: String /* (message: SessionMessage.Info) => Effect.Effect<void> */,
}
pub fn update(_adapter: Adapter, _event: String /* SessionEvent.DurableEvent */) {
    // const created = DateTime.makeUnsafe(event.created)
    //
    //   const updateOwnedAssistant = (messageID: SessionMessage.ID, recipe: (draft: DraftAssistant) => void) =>
    //     Effect.gen(function* () {
    //       const assistant = yield* adapter.getAssistant(messageID)
    //       if (!assistant) return
    //       yield* adapter.updateAssistant(produce(assistant, recipe))
    //     })
    //
    //   const clearCurrentRetry = Effect.gen(function* () {
    //     const assistant = yield* adapter.getCurrentAssistant()
    //     if (!assistant?.retry) return
    //     yield* adapter.updateAssistant(
    //       produce(assistant, (draft) => {
    //         draft.retry = undefined
    //       }),
    //     )
    //   })
    //
    //   const idle = (outcome: SessionMessage.Idle["outcome"], error?: SessionMessage.Idle["error"]) =>
    //     clearCurrentRetry.pipe(
    //       Effect.andThen(
    //         adapter.appendMessage(
    //           SessionMessage.Idle.make({
    //             id: SessionMessage.ID.fromEvent(event.id),
    //             type: "idle",
    //             outcome,
    //             error,
    //             metadata: event.metadata,
    //             time: { created },
    //           }),
    //         ),
    //       ),
    //     )
    //
    //   const project = pipe(
    //     Match.type<SessionEvent.DurableEvent>(),
    //     Match.discriminatorsExhaustive("type")({
    //       "session.created": () => Effect.void,
    //       "session.viewed": () => Effect.void,
    //       "session.archived": () => Effect.void,
    //       "session.unarchived": () => Effect.void,
    //       "session.message.content.updated": (event) =>
    //         adapter.replaceAssistantParts(event.data.messageID, decodeAssistantContent(event.data.content)),
    //       "session.usage.recorded": () => Effect.void,
    //       "session.agent.selected": (event) =>
    //         Effect.gen(function* () {
    //           const previous = event.data.previous ?? (yield* adapter.getAgent())
    //           yield* adapter.appendMessage(
    //             SessionMessage.AgentSelected.make({
    //               id: SessionMessage.ID.fromEvent(event.id),
    //               type: "agent-switched",
    //               metadata: event.metadata,
    //               agent: event.data.agent,
    //               previous,
    //               time: { created },
    //             }),
    //           )
    //         }),
    //       "session.model.selected": (event) =>
    // // ... (truncated 384 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type DraftAssistant = WritableDraft<SessionMessage.Assistant>

const decodeAssistantContent = Schema.decodeUnknownSync(Schema.Array(SessionMessage.AssistantContent))

const projectTerminalSnapshot = (draft: DraftAssistant, event: SessionEvent.Step.Ended | SessionEvent.Step.Failed) => {
  if (event.data.snapshot || event.data.files)
    draft.snapshot = {
      ...draft.snapshot,
      end: event.data.snapshot,
      files: event.data.files ? Array.from(event.data.files) : undefined,
    }
}"#;

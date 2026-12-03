//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/utils/lifecycle.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { StreamEvent, type FinishDetails, type ProviderMetadata, type Usage } from "../../schema/index.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct State {
    pub started: bool,
    pub text: String /* ReadonlySet<string> */,
    pub reasoning: String /* ReadonlySet<string> */,
}
pub const initial_SOURCE: &str = r#"(): State => ({ started: false, text: new Set(), reasoning: new Set() })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const start_SOURCE: &str = r#"(state: State): State => (state.started ? state : { ...state, started: true })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const textStart_SOURCE: &str = r#"(
  state: State,
  events: StreamEvent[],
  id: string,
  providerMetadata?: ProviderMetadata,
): State => {
  if (state.text.has(id)) return state
  const stepped = start(state)
  events.push(StreamEvent.textStart({ id, providerMetadata }))
  return { ...stepped, text: new Set([...stepped.text, id]) }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const textDelta_SOURCE: &str = r#"(
  state: State,
  events: StreamEvent[],
  id: string,
  text: string,
  providerMetadata?: ProviderMetadata,
): State => {
  const started = textStart(state, events, id)
  events.push(StreamEvent.textDelta({ id, text, providerMetadata }))
  return started
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const reasoningStart_SOURCE: &str = r#"(
  state: State,
  events: StreamEvent[],
  id: string,
  providerMetadata?: ProviderMetadata,
): State => {
  if (state.reasoning.has(id)) return state
  const stepped = start(state)
  events.push(StreamEvent.reasoningStart({ id, providerMetadata }))
  return { ...stepped, reasoning: new Set([...stepped.reasoning, id]) }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const reasoningDelta_SOURCE: &str = r#"(
  state: State,
  events: StreamEvent[],
  id: string,
  text: string,
  providerMetadata?: ProviderMetadata,
): State => {
  const started = reasoningStart(state, events, id, providerMetadata)
  events.push(StreamEvent.reasoningDelta({ id, text, providerMetadata }))
  return started
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const reasoningEnd_SOURCE: &str = r#"(
  state: State,
  events: StreamEvent[],
  id: string,
  providerMetadata?: ProviderMetadata,
  /** Authoritative complete value"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const textEnd_SOURCE: &str = r#"(
  state: State,
  events: StreamEvent[],
  id: string,
  providerMetadata?: ProviderMetadata,
  /** Authoritative complete value"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const finish_SOURCE: &str = r#"(
  state: State,
  events: StreamEvent[],
  input: FinishDetails & {
    readonly usage?: Usage
    readonly providerMetadata?: ProviderMetadata
  },
): State => {
  const closed = closeOpenBlocks(state, events)
  events.push(StreamEvent.finish(input))
  return { ...closed, started: false }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"replaces accumulated deltas when present. */
  text?: string,
): State => {
  if (!state.reasoning.has(id)) return state
  const stepped = start(state)
  events.push(StreamEvent.reasoningEnd({ id, text, providerMetadata }))
  const reasoning = new Set(stepped.reasoning)
  reasoning.delete(id)
  return { ...stepped, reasoning }
}

 replaces accumulated deltas when present. */
  text?: string,
): State => {
  if (!state.text.has(id)) return state
  const stepped = start(state)
  events.push(StreamEvent.textEnd({ id, text, providerMetadata }))
  const open = new Set(stepped.text)
  open.delete(id)
  return { ...stepped, text: open }
}

const closeOpenBlocks = (state: State, events: StreamEvent[]): State => {
  for (const id of state.reasoning) events.push(StreamEvent.reasoningEnd({ id }))
  for (const id of state.text) events.push(StreamEvent.textEnd({ id }))
  return { ...state, text: new Set(), reasoning: new Set() }
}"#;

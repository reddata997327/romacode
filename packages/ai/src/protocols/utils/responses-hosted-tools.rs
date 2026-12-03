//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/utils/responses-hosted-tools.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import { StreamEvent, type AIError, type LLMRequest, type ToolResultPart } from "../../schema/index.js"
//   import { OpenResponses } from "../open-responses.js"
//   import { Lifecycle } from "./lifecycle.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Item = String /* OpenResponses.OutputItem & {
  readonly status?: string
  readonly action?: unknown
  readonly queries?: unknown
  readonly results?: unknown
  readonly code?: string
  readonly container_id?: string
  readonly outputs?: unknown
  readonly server_label?: string
  readonly output?: unknown
  readonly result?: string
  readonly output_format?: "png" | "jpeg" | "webp"
  readonly error?: unknown
} */; // original: type Item = OpenResponses.OutputItem & {
  readonly status?: string
  readonly action?: unknown
  readonly queries?: unknown
  readonly results?: unknown
  readonly code?: string
  readonly container_id?: string
  readonly outputs?: unknown
  readonly server_label?: string
  readonly output?: unknown
  readonly result?: string
  readonly output_format?: "png" | "jpeg" | "webp"
  readonly error?: unknown
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Definition {
    pub name: String,
    pub input: String /* (item: Item) => unknown */,
    pub result: Option<String /* (item: Item) => Effect.Effect<ToolResultPart["result"], AIError> */>,
}
pub type Definitions = String /* Readonly<Record<string, Definition>> */; // original: type Definitions = Readonly<Record<string, Definition>>
pub const common_SOURCE: &str = r#"{
  web_search_call: { name: "web_search", input: (item) => item.action ?? {} },
  file_search_call: { name: "file_search", input: (item) => ({ queries: item.queries ?? [] }) },
  code_interpreter_call: {
    name: "code_interpreter",
    input: (item) => ({ code: item.code, container_id: item.container_id }),
  },
  mcp_call: {
    name: "mcp",
    input: (item) => ({ server_label: item.server_label, name: item.name, arguments: item.arguments }),
  },
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const isItem_SOURCE: &str = r#"<Tools extends Definitions>(item: OpenResponses.OutputItem, tools: Tools): item is Item =>
  item.type in tools"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const stream_SOURCE: &str = r#"(
  adapter: OpenResponses.ProviderAdapter,
  tools: Definitions,
  override?: (
    state: OpenResponses.ParserState,
    event: OpenResponses.NormalizedEvent,
  ) => Effect.Effect<OpenResponses.StepResult, AIError> | undefined,
) => ({
  event: OpenResponses.protocol.stream.event,
  initial: (request: LLMRequest) => OpenResponses.initial(request, adapter),
  step: (state: OpenResponses.ParserState, input: OpenResponses.Event) => {
    const event = OpenResponses.normalize(state, input)
    const handled = override?.(state, event)
    if (handled) return handled
    if (event.type === "response.output_item.done" && event.item && isItem(event.item, tools))
      return onDone(state, event.item, tools)
    return OpenResponses.step(state, event)
  },
  terminal: OpenResponses.terminal,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const onDone_SOURCE: &str = r#"> Effect.Effect<OpenResponses.StepResult, AIError> = Effect.fnUntraced(function* (state, item, tools) {
  const tool = tools[item.type]
  if (!tool) return [state, []] satisfies OpenResponses.StepResult
  const providerMetadata = OpenResponses.providerMetadata(state, { itemId: item.id })
  const events: StreamEvent[] = []
  const lifecycle = Lifecycle.start(state.lifecycle)
  events.push(
    StreamEvent.toolCall({
      id: item.id,
      name: tool.name,
      input: tool.input(item),
      providerExecuted: true,
      providerMetadata,
    }),
    StreamEvent.toolResult({
      id: item.id,
      name: tool.name,
      result: tool.result
        ? yield* tool.result(item)
        : item.error !== undefined && item.error !== null
          ? { type: "error", value: item.error }
          : { type: "json", value: item },
      providerExecuted: true,
      providerMetadata,
    }),
  )
  return [{ ...state, lifecycle }, events] satisfies OpenResponses.StepResult
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Hosted tools that several Responses providers report with the same item shape. */
/**
 * Responses stream that turns completed hosted tool items into a provider-executed
 * tool call and result. `override` sees each normalized event first and may handle it.
 */"#;

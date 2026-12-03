//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/openai-compatible-chat.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Route } from "../route/client.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import * as OpenAIChat from "./openai-chat.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const route_SOURCE: &str = r#"Route.make({
  id: ADAPTER,
  providerMetadataKey: "openai",
  protocol: OpenAIChat.protocol,
  endpoint: Endpoint.path("/chat/completions"),
  framing: OpenAIChat.framing,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

/// Minimal std-only JSON value for provider error payloads.
#[derive(Debug, Clone, PartialEq)]
pub enum ProviderErrorValue {
    Str(String),
    Num(f64),
    Bool(bool),
    Null,
    Obj(Vec<(String, ProviderErrorValue)>),
    Arr(Vec<ProviderErrorValue>),
}

/// `error` object decoded from a chat completion stream frame; the shared
/// OpenAIChat stream step used end-to-end by this route decodes it before
/// enqueueing the error part.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatStreamError {
    pub value: ProviderErrorValue,
}

/// Payload of the enqueued stream error part. The pre-patch behavior flattened
/// the object to `StreamErrorPart::Message(message)`; the vendored form keeps
/// code, param, name and metadata fields instead of dropping them.
#[derive(Debug, Clone, PartialEq)]
pub enum StreamErrorPart {
    Message(String),
    Object(ProviderErrorValue),
}

// vendored from @ai-sdk/openai-compatible@2.0.41 patch: stream error parts carry the full provider error object instead of only its message string
pub fn stream_error_part(error: &ChatStreamError) -> StreamErrorPart {
    StreamErrorPart::Object(error.value.clone())
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const ADAPTER = "openai-compatible-chat"

/**
 * Route for non-OpenAI providers that expose an OpenAI Chat-compatible
 * `/chat/completions` endpoint. Reuses `OpenAIChat.protocol` end-to-end and
 * overrides only the route id so providers can be resolved per-family without
 * colliding with native OpenAI. Provider helpers configure the route endpoint
 * before model selection.
 */"#;

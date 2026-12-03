//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/public.ts`.
//!
// Original imports:
//   export { isContextOverflow, isRetryable } from "./provider-error.js"
//   export { ... } from "./schema/index.js"
//   export { ImageAspectRatio, ImageEvent, ImageModel, ImageModelSchema, ImageResponse } from "./image.js"
//   export { VideoAspectRatio, VideoDuration, VideoModel, VideoModelSchema, VideoResponse } from "./video.js"
//   export { ... } from "./decision.js"
//   export { EmbeddingModel, EmbeddingModelSchema, EmbeddingResponse, EmbeddingUsage, EmbeddingValue } from "./embedding.js"
//   export { Media } from "./media.js"
//   export type { ... } from "./generation.js"
//   export type { ... } from "./tool.js"
//   export type { LLM, LLMLoopInput, LLMRequestInput, ObjectResponse } from "./llm.js"
//   export type { Collected, CollectResult } from "./loop.js"
//   export type { HttpHandler, HttpMiddleware } from "./route/executor-service.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Public error-predicate re-exports (`provider-error.ts`). The classification
/// internals stay out of the public surface of this port.
pub mod provider_predicates {
    pub use crate::provider_error_shim::{isContextOverflow, isRetryable};
}

/// Shim for the two public predicates; the classifier lives in the provider
/// protocol layers.
pub mod provider_error_shim {
    /// Whether a failure is an `AIError` the provider rejected because the
    /// request exceeds the model's context window.
    pub fn isContextOverflow(reason_tag: &str, classification: Option<&str>) -> bool {
        reason_tag == "InvalidRequest" && classification == Some("context-overflow")
    }
    /// Whether a failure may succeed when sent again.
    pub fn isRetryable(retryable: bool) -> bool {
        retryable
    }
}

// ---------------------------------------------------------------------------
// Re-exports from `schema/index.js`, mirroring the original barrel list.
// ---------------------------------------------------------------------------

pub use crate::schema_ids::{
    ContentBlockID, ModelID, ProviderID, ResponseID, ToolCallID,
};
pub use crate::schema_options::{
    CacheHint, CachePolicy, CachePolicyObject, CacheTTL, GenerationOptions, HttpTimeout,
    LanguageModelCompatibility, ProviderMetadata, ProviderOptions, ReasoningEffort, ReasoningEfforts,
    RequestEncoding,
};
pub use crate::schema_messages::{
    AssistantMessage, CompactionPart, ContentPart, EffortPart, FinishReason, Freeform, LanguageModel,
    LanguageModelSchema, MediaPart, MediaUsage, Message, MessageRole, ReasoningPart, SystemMessage,
    SystemPart, TextPart, ToolCallID as ToolCallIDMessage, ToolCallPart, ToolChanges, ToolDefinition,
    ToolMessage, ToolNamespace, ToolOutput, ToolResultPart, ToolResultValue, ToolChoice, Usage,
    UserMessage, CompactionResponse, CompactionCheckpointResponse, ToolEntry,
};
pub use crate::schema_events::{
    Finish, FinishDetails, MediaEvent, RawEvent, ReasoningDelta, ReasoningEnd, ReasoningStart,
    StepFinish, StepStart, StreamEvent, TextDelta, TextEnd, TextStart, ToolCall, ToolInputDelta,
    ToolInputEnd, ToolInputError, ToolInputStart, ToolResult,
};
pub use crate::schema_errors_shim::{
    AIError, AIErrorReason, HttpContext, HttpRateLimitDetails, InvalidProviderOutputError,
    InvalidRequestError, ProviderConfigurationError, ProviderInternalError, TimeoutError,
    TransportError, TransportOperation, TransportType, UnknownProviderError, UnsupportedOperationError,
};

/// Placeholder modules standing in for the schema barrel, so the re-export
/// names keep their shape without cross-crate code generation. Real types
/// live in the `schema` package of this repository.
pub mod schema_ids {
    pub type ModelID = String;
    pub type ProviderID = String;
    pub type ResponseID = String;
    pub type ContentBlockID = String;
    pub type ToolCallID = String;
}
pub mod schema_options {
    pub type CacheTTL = String;
    pub type CacheHint = String;
    pub type CachePolicyObject = Vec<(String, String)>;
    pub type CachePolicy = CachePolicyObject;
    pub type GenerationOptions = Vec<(String, String)>;
    pub type HttpTimeout = u64;
    pub type RequestEncoding = &'static str;
    pub type ReasoningEffort = &'static str;
    pub type ReasoningEfforts = Vec<&'static str>;
    pub type LanguageModelCompatibility = &'static str;
    pub type ProviderMetadata = Vec<(String, String)>;
    pub type ProviderOptions = Vec<(String, String)>;
}
pub mod schema_messages {
    pub type MessageRole = &'static str;
    pub type SystemPart = String;
    pub type TextPart = String;
    pub type MediaPart = Vec<(String, String)>;
    pub type ToolResultValue = String;
    pub type ToolOutput = String;
    pub type ToolCallPart = String;
    pub type ToolResultPart = String;
    pub type ReasoningPart = String;
    pub type CompactionPart = String;
    pub type EffortPart = String;
    pub type ContentPart = String;
    pub type ToolChanges = String;
    pub type Message = String;
    pub type SystemMessage = String;
    pub type UserMessage = String;
    pub type AssistantMessage = String;
    pub type ToolMessage = String;
    pub type Freeform = String;
    pub type ToolDefinition = String;
    pub type ToolNamespace = String;
    pub type ToolEntry = String;
    pub type ToolChoice = String;
    pub type FinishReason = String;
    pub type Usage = String;
    pub type MediaUsage = String;
    pub type CompactionResponse = String;
    pub type CompactionCheckpointResponse = String;
    pub use super::schema_ids::ToolCallID as ToolCallIDMessage;
}
pub mod schema_events {
    pub type StepStart = String;
    pub type TextStart = String;
    pub type TextDelta = String;
    pub type TextEnd = String;
    pub type ReasoningStart = String;
    pub type ReasoningDelta = String;
    pub type ReasoningEnd = String;
    pub type ToolInputStart = String;
    pub type ToolInputDelta = String;
    pub type ToolInputEnd = String;
    pub type ToolInputError = String;
    pub type ToolCall = String;
    pub type ToolResult = String;
    pub type FinishDetails = String;
    pub type StepFinish = String;
    pub type Finish = String;
    pub type MediaEvent = String;
    pub type RawEvent = String;
    pub type StreamEvent = String;
}
/// The error-namespace shim: the port carries the transport and provider
/// failure shapes; the remaining classifier variants stay in the provider
/// protocol layers.
pub mod schema_errors_shim {
    #[derive(Debug, Clone, PartialEq)]
    pub struct AIError {
        pub reason_tag: &'static str,
        pub message: String,
    }
    pub type AIErrorReason = &'static str;
    pub type HttpContext = Vec<(String, String)>;
    pub type HttpRateLimitDetails = Vec<(String, String)>;
    pub type InvalidRequestError = String;
    pub type UnsupportedOperationError = String;
    pub type ProviderConfigurationError = String;
    pub type RateLimitError = String;
    pub type ProviderInternalError = String;
    pub type TransportType = &'static str;
    pub type TransportOperation = &'static str;
    pub type TransportError = String;
    pub type InvalidProviderOutputError = String;
    pub type UnknownProviderError = String;
    pub type TimeoutError = String;
}

// ---------------------------------------------------------------------------
// Modality re-exports.
// ---------------------------------------------------------------------------

pub use crate::image_public::{ImageAspectRatio, ImageEvent, ImageModel, ImageModelSchema, ImageResponse};
pub use crate::video_public::{VideoAspectRatio, VideoDuration, VideoModel, VideoModelSchema, VideoResponse};
pub use crate::decision_public::{DecisionModel, DecisionModelSchema, DecisionPart, DecisionResponse, DecisionUsage};
pub use crate::embedding_public::{EmbeddingModel, EmbeddingModelSchema, EmbeddingResponse, EmbeddingUsage, EmbeddingValue};
pub use crate::media::Media;

pub mod image_public {
    pub type ImageAspectRatio = &'static str;
    pub type ImageEvent = String;
    pub type ImageModel = (String, String);
    pub type ImageModelSchema = String;
    pub type ImageResponse = Vec<u8>;
}
pub mod video_public {
    pub type VideoAspectRatio = &'static str;
    pub type VideoDuration = u64;
    pub type VideoModel = (String, String);
    pub type VideoModelSchema = String;
    pub type VideoResponse = Vec<u8>;
}
pub mod decision_public {
    pub type DecisionModel = (String, String);
    pub type DecisionModelSchema = String;
    pub type DecisionPart = String;
    pub type DecisionResponse = Vec<(String, String)>;
    pub type DecisionUsage = String;
}
pub mod embedding_public {
    pub type EmbeddingModel = (String, String);
    pub type EmbeddingModelSchema = String;
    pub type EmbeddingResponse = Vec<Vec<f32>>;
    pub type EmbeddingUsage = String;
    pub type EmbeddingValue = Vec<f32>;
}
pub mod media {
    #[derive(Debug, Clone, Default, PartialEq)]
    pub struct Media;
}

// ---------------------------------------------------------------------------
// Type re-exports from generation.ts, tool.ts, llm.ts, loop.ts and the route
// executor.
// ---------------------------------------------------------------------------

pub use crate::generation::{AwaitOptions as GenerationAwaitOptions, Event as GenerationEvent, Poll,
    Reason as GenerationReason, Snapshot as GenerationSnapshot, Status as GenerationStatus, GenerationRoute as GenerationRouteType};
pub use crate::tool::{ExecutableTool, Tool, ToolChangesInput, ToolExecuteContext, ToolInput,
    ToolInputType, ToolModelOutputInput, ToolOptions, ToolOutputSchema, ToolOutputValue,
    ToolSchema, ToolToModelOutput};
pub use crate::llm::{LLMLoopInput, LLMRequestInput, ObjectResponse};
pub use crate::loop::{Collected};
pub use crate::route_executor_shim::{HttpHandler, HttpMiddleware as RouteHttpMiddleware};

pub mod route_executor_shim {
    /// Request handler the executor dispatches through.
    pub type HttpHandler =
        Box<dyn Fn(&crate::fetch_middleware_shim::HttpRequest) -> Result<crate::fetch_middleware_shim::HttpResponse, String> + Send + Sync>;
    /// Middleware wrapping a handler.
    pub type HttpMiddleware = Box<
        dyn Fn(
                &crate::fetch_middleware_shim::HttpRequest,
                &mut dyn FnMut(&crate::fetch_middleware_shim::HttpRequest) -> Result<crate::fetch_middleware_shim::HttpResponse, String>,
            ) -> Result<crate::fetch_middleware_shim::HttpResponse, String>
            + Send
            + Sync,
    >;
}
pub mod fetch_middleware_shim {
    pub use crate::fetch_middleware::{HttpRequest, HttpResponse};
}

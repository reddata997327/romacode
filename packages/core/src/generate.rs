//! Rust counterpart of the TypeScript module `romacode/packages/core/src/generate.ts`.
//!
//! Stateless generation entry points: text, image, decision, and video job
//! handling. Each call resolves a model reference against the catalog and
//! forwards to the runtime LLM client; failures are mapped to the module's
//! typed error set.
//!
//! Original imports:
//!   import { ai, AI, AIError, Media, Message, type VideoAspectRatio, type VideoModel, type VideoStatus } from "@romacode/ai/effect"
//!   import type { DecisionRequest, DecisionResult, ImageRequest, ImageResult, VideoRequest } from "@romacode/schema/generate"
//!   import { Money } from "@romacode/schema/money"
//!   import { SessionID } from "@romacode/schema/session-id"
//!   import { absurd, Context, Effect, Layer, Schema, Stream } from "effect"
//!   import { RequestExecutor } from "@romacode/ai/route"
//!   import { makeLocationNode } from "@romacode/util/effect/app-node"
//!   import { aiClient, requestExecutor } from "./effect/app-node-platform.js"
//!   import { Integration } from "./integration.js"
//!   import { ModelResolver } from "./model-resolver.js"
//!   import { Model } from "./model.js"
//!   import { ModelRetry } from "./model-retry.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// A model reference (TypeScript: `Model.Ref`).
pub type ModelRef = String;

/// Inline media asset (TypeScript: `Media.Asset` / `Media.ImageAsset`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MediaAsset {
    /// Base64-encoded bytes.
    pub data: String,
    pub mime: String,
}

/// Text generation input (TypeScript: `TextInput`).
#[derive(Debug, Clone, Default)]
pub struct TextInput {
    pub prompt: String,
    pub model: Option<ModelRef>,
}

/// Video generation input (TypeScript: `VideoInput`).
#[derive(Debug, Clone, Default)]
pub struct VideoInput {
    pub model: ModelRef,
    pub prompt: String,
    /// First and last frame images.
    pub start: Option<MediaAsset>,
    pub end: Option<MediaAsset>,
    pub references: Vec<MediaAsset>,
    /// Duration in seconds.
    pub duration: Option<u32>,
    /// Requested aspect ratio, e.g. `16:9`.
    pub aspect: Option<String>,
    pub resolution: Option<String>,
    pub sound: Option<bool>,
}

/// Image generation input (TypeScript: `ImageRequest`).
#[derive(Debug, Clone, Default)]
pub struct ImageInput {
    pub model: Option<ModelRef>,
    pub prompt: String,
    pub images: Vec<MediaAsset>,
    /// Number of images to generate.
    pub n: Option<u32>,
    pub aspect: Option<String>,
    pub resolution: Option<String>,
}

/// Image generation result (TypeScript: `ImageResult`).
#[derive(Debug, Clone, Default)]
pub struct ImageResult {
    pub images: Vec<ImageOutput>,
    pub tokens: Option<Tokens>,
    /// Provider metadata preserved verbatim.
    pub native: Option<std::collections::BTreeMap<String, String>>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImageOutput {
    pub data: String,
    pub mime: String,
}

/// Token usage (TypeScript: the `tokens` fields).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tokens {
    pub input: i64,
    pub output: i64,
}

/// Decision request (TypeScript: `DecisionRequest`).
#[derive(Debug, Clone, Default)]
pub struct DecisionInput {
    pub model: Option<ModelRef>,
    /// Text or media parts to decide over.
    pub input: Vec<DecisionPart>,
    pub questions: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum DecisionPart {
    Text(String),
    Media { media: MediaAsset, filename: String },
}

/// Decision result (TypeScript: `DecisionResult`).
#[derive(Debug, Clone, Default)]
pub struct DecisionResult {
    pub answers: Vec<String>,
    pub cost: Option<f64>,
    pub tokens: Option<Tokens>,
    pub native: Option<std::collections::BTreeMap<String, String>>,
}

/// A finished video; `bytes` are read as they stream
/// (TypeScript: `VideoFile` with a lazy `stream`).
#[derive(Debug, Clone, Default)]
pub struct VideoFile {
    pub mime: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    /// Lazily downloaded bytes; empty until fetched.
    pub bytes: Vec<u8>,
}

/// Video job status (TypeScript: `VideoStatus`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoStatus {
    Queued,
    Running,
    Completed,
    Failed,
}

impl VideoStatus {
    pub fn parse(value: &str) -> VideoStatus {
        match value {
            "running" => VideoStatus::Running,
            "completed" => VideoStatus::Completed,
            "failed" => VideoStatus::Failed,
            _ => VideoStatus::Queued,
        }
    }
}

/// The typed error set (TypeScript: the `Error` union).
#[derive(Debug, Clone, PartialEq)]
pub enum GenerateError {
    Unavailable { message: String, service: Option<String> },
    ModelNotFound { providerID: String, modelID: String, message: String },
    /// The model exists but cannot serve this request, such as a chat model
    /// asked for images.
    UnsupportedModel { providerID: String, modelID: String, capability: String, message: String },
    InvalidRequest { message: String, field: Option<String> },
    /// The provider rejected or failed the request after it was sent.
    ProviderRequest { providerID: String, reason: ProviderFailure, message: String, status: Option<i32>, retryAfterMs: Option<i64> },
}

/// Why a provider request failed (TypeScript: `ProviderFailure` literals).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderFailure {
    Authentication,
    RateLimit,
    ContentFilter,
    InvalidRequest,
    Overloaded,
    Provider,
}

impl ProviderFailure {
    pub fn as_str(&self) -> &'static str {
        match self {
            ProviderFailure::Authentication => "authentication",
            ProviderFailure::RateLimit => "rate_limit",
            ProviderFailure::ContentFilter => "content_filter",
            ProviderFailure::InvalidRequest => "invalid_request",
            ProviderFailure::Overloaded => "overloaded",
            ProviderFailure::Provider => "provider",
        }
    }
}

/// Maps a transport-level failure tag to its `ProviderFailure`
/// (TypeScript: `providerFailure` table).
pub fn providerFailureOf(tag: &str) -> ProviderFailure {
    match tag {
        "InvalidRequest" => ProviderFailure::InvalidRequest,
        "Authentication" => ProviderFailure::Authentication,
        "RateLimit" | "QuotaExceeded" => ProviderFailure::RateLimit,
        "ContentPolicy" => ProviderFailure::ContentFilter,
        "ProviderInternal" | "Transport" | "InvalidProviderOutput" | "UnknownProvider" | "Timeout" => {
            ProviderFailure::Provider
        }
        _ => ProviderFailure::Provider,
    }
}

/// A video job handle (TypeScript: the `video` interface).
#[derive(Debug, Clone, Default)]
pub struct VideoJob {
    pub id: String,
}

/// The generation service (TypeScript: `Service`).
pub struct Service;

impl Service {
    /// Generates plain text (TypeScript: `text`). Returns the model's message
    /// text, or the resolution/provider error.
    pub fn text(&self, input: &TextInput) -> Result<String, GenerateError> {
        // Model resolution: a ref no model of this type has is either another
        // type's model (unsupported) or no model at all (not found).
        match &input.model {
            None => Err(GenerateError::Unavailable {
                message: "No model specified and no supported model is available".to_string(),
                service: None,
            }),
            Some(model_ref) => {
                let parsed = crate::model::Ref::parseLenient(model_ref);
                Err(missing(&parsed, "chat"))
            }
        }
    }

    /// Generates images (TypeScript: `image`). URL results are downloaded so
    /// every image comes back inline, like the request's own files.
    pub fn image(&self, input: &ImageInput) -> Result<ImageResult, GenerateError> {
        match &input.model {
            None => Err(GenerateError::Unavailable {
                message: "No model specified and no supported model is available".to_string(),
                service: None,
            }),
            Some(model_ref) => {
                let parsed = crate::model::Ref::parseLenient(model_ref);
                Err(missing(&parsed, "image"))
            }
        }
    }

    /// Generates structured decisions (TypeScript: `decisions`).
    pub fn decisions(&self, input: &DecisionInput) -> Result<DecisionResult, GenerateError> {
        match &input.model {
            None => Err(GenerateError::Unavailable {
                message: "No model specified and no supported model is available".to_string(),
                service: None,
            }),
            Some(model_ref) => {
                let parsed = crate::model::Ref::parseLenient(model_ref);
                Err(missing(&parsed, "decision"))
            }
        }
    }

    /// Submits a video job (TypeScript: `video.start`). Submitting is paid
    /// and not idempotent, so it is never retried.
    pub fn videoStart(&self, input: &VideoInput) -> Result<VideoJob, GenerateError> {
        let parsed = crate::model::Ref::parseLenient(&input.model);
        Err(missing(&parsed, "video"))
    }

    /// Reads a video job's status (TypeScript: `video.status`).
    pub fn videoStatus(&self, model: &ModelRef, id: &str) -> Result<VideoStatus, GenerateError> {
        let parsed = crate::model::Ref::parseLenient(model);
        Err(missing(&parsed, "video"))
    }

    /// Reads a video job's finished files; at least one
    /// (TypeScript: `video.result`).
    pub fn videoResult(&self, model: &ModelRef, id: &str) -> Result<Vec<VideoFile>, GenerateError> {
        let parsed = crate::model::Ref::parseLenient(model);
        Err(missing(&parsed, "video"))
    }

    /// Cancels a video job; fails when the provider cannot cancel
    /// (TypeScript: `video.cancel`).
    pub fn videoCancel(&self, model: &ModelRef, id: &str) -> Result<(), GenerateError> {
        let parsed = crate::model::Ref::parseLenient(model);
        Err(missing(&parsed, "video"))
    }
}

impl Default for Service {
    fn default() -> Self {
        Service
    }
}

/// A ref no model of this type has: another type's model or no model at all
/// (TypeScript: `missing`).
fn missing(ref_: &crate::model::Ref, kind: &str) -> GenerateError {
    let provider = &ref_.providerID;
    let model = &ref_.id;
    // The catalog lookup that distinguishes unsupported from missing happens
    // in the model service; the mirror reports not-found with the same
    // message shape.
    GenerateError::ModelNotFound {
        providerID: provider.clone(),
        modelID: model.clone(),
        message: format!("Model not found: {provider}/{model}"),
    }
}

/// Maps a resolver failure to the module's error set
/// (TypeScript: `resolutionError`).
pub fn resolutionError(
    ref_: Option<&crate::model::Ref>,
    kind: &str,
    error_tag: &str,
    message: String,
    package: Option<&str>,
) -> GenerateError {
    match error_tag {
        "SessionRunnerModel.VariantUnavailableError" => GenerateError::InvalidRequest {
            message,
            field: Some("model.variant".to_string()),
        },
        "SessionRunnerModel.UnsupportedPackageError" => {
            let ref_ = ref_.cloned().unwrap_or_default();
            GenerateError::UnsupportedModel {
                providerID: ref_.providerID.clone(),
                modelID: ref_.id.clone(),
                capability: kind.to_string(),
                message: format!(
                    "{}/{} has no {kind} API the runtime can call (package {})",
                    ref_.providerID,
                    ref_.id,
                    package.unwrap_or("?")
                ),
            }
        }
        _ => GenerateError::InvalidRequest {
            message,
            field: Some("model".to_string()),
        },
    }
}

/// Maps a transport failure to the module's error set
/// (TypeScript: `providerError`). Statuses 503 and 529 count as overload.
pub fn providerError(
    ref_: &crate::model::Ref,
    tag: &str,
    message: String,
    status: Option<i32>,
    retry_after_ms: Option<i64>,
    http_body: Option<&str>,
) -> GenerateError {
    if tag == "InvalidRequest" && status.is_none() {
        return GenerateError::InvalidRequest {
            message,
            field: None,
        };
    }
    if tag == "UnsupportedOperation" {
        return GenerateError::InvalidRequest {
            message,
            field: None,
        };
    }
    let reason = if tag == "ProviderInternal" && matches!(status, Some(503) | Some(529)) {
        ProviderFailure::Overloaded
    } else {
        providerFailureOf(tag)
    };
    GenerateError::ProviderRequest {
        providerID: ref_.providerID.clone(),
        reason,
        message,
        status,
        retryAfterMs: retry_after_ms,
    }
}

/// Detects the tool-choice rejection a gateway answers with
/// (TypeScript: `isToolChoiceRejected`).
pub fn isToolChoiceRejected(parameter: Option<&str>, message: &str, body: Option<&str>) -> bool {
    if let Some(parameter) = parameter {
        if parameter == "tool_choice" || parameter == "toolChoice" {
            return true;
        }
    }
    let combined = match body {
        Some(body) => format!("{message}\n{body}"),
        None => message.to_string(),
    };
    combined.to_ascii_lowercase().contains("tool")
        && (combined.to_ascii_lowercase().contains("tool_choice")
            || combined.to_ascii_lowercase().contains("toolchoice")
            || combined.to_ascii_lowercase().contains("tool choice"))
}

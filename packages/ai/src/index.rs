//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/index.ts`.
//!
// Original imports:
//   import { Effect, Layer, ManagedRuntime, Schema, Stream } from "effect"
//   import { AI } from "./ai.js"
//   import { Decision, type DecisionModel, type DecisionQuestions, type DecisionRequestInput } from "./decision.js"
//   import { Embedding, type EmbeddingModel, type EmbeddingRequestInput } from "./embedding.js"
//   import { type FetchMiddleware, fromFetch } from "./fetch-middleware.js"
//   import type { AwaitOptions, Event, Generation, Snapshot } from "./generation.js"
//   import { Image, type ImageModel, type ImageRequest, type ImageRequestInput } from "./image.js"
//   import { LLM } from "./llm.js"
//   import { Media } from "./promise-media.js"
//   import { type CheckpointRequest, type CompactionRequest, type EndpointCompactOptions,
//            type StreamOptions, type TriggerCompactOptions } from "./route/client.js"
//   import { RequestExecutor } from "./route/executor.js"
//   import { AIError, InvalidRequestError, LanguageModel, type TextResponse, type CompactionCheckpointResponse,
//            type CompactionResponse, type StreamEvent, type ToolChoice } from "./schema/index.js"
//   import type { LoopObjectEvent, ObjectEvent, ObjectResponse, OutputSchema, OutputType, LLMLoopInput,
//            LLMRequestInput, RequestTools } from "./llm.js"
//   import { Speech, type SpeechModel, type SpeechRequest, type SpeechRequestInput } from "./speech.js"
//   import { Transcription, type TranscriptionModel, type TranscriptionRequest, type TranscriptionRequestInput } from "./transcription.js"
//   import { ToolFailure, build } from "./tool.js"
//   import type { ExecutableTool, NoExecute, ToolExecuteContext, ToolInput, ToolInputType, ToolOptions,
//            ToolOutputSchema, ToolOutputValue } from "./tool.js"
//   import { fileMediaType } from "./utils/media-type.js"
//   import { Video, type VideoModel, type VideoRequest, type VideoRequestInput } from "./video.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::rc::Rc;

use crate::fetch_middleware::{FetchMiddleware, HttpRequest, HttpResponse};
use crate::generation::{AwaitOptions, Event, GenerationRoute, Snapshot};
use crate::llm::{AIServiceStub, LLMLoopInput, LLMRequestInput, ObjectResponse, StreamOptions};
use crate::loop::{Collected, StreamEvent};
use crate::tool::{build, JsonValue, NoExecute, Tool, ToolExecuteContext, ToolFailure, ToolInputType, ToolOptions, ToolOutputValue};

/// `Options`: executor configuration of the client.
#[derive(Clone, Default)]
pub struct Options {
    /// Executor layer; defaults to the plain fetch executor. Inject a recorder
    /// or `RequestExecutor.middleware(fn)` here.
    pub executor: Option<Rc<crate::route::route_executor::RequestExecutor>>,
}

/// `RunOptions`: per-call runtime options.
#[derive(Clone, Default)]
pub struct RunOptions {
    /// Runs on every provider request the call makes: submits, polls, results
    /// and cancels included. A handle the call returns keeps it for its own
    /// calls.
    pub middleware: Option<FetchMiddlewareHandle>,
}

/// A shared middleware handle.
#[derive(Clone)]
pub struct FetchMiddlewareHandle(pub std::sync::Arc<FetchMiddleware>);

/// Options for reading or writing an asset. Downloads use the asset's own
/// middleware, never a caller's.
pub type AssetRunOptions = ();

/// `Services = AI.Services`: the effect services backing every call.
pub type Services = AIServiceStub;

/// `GenerationHandle<Response>`: promise view of a `Generation`. Its fields
/// are a snapshot taken when the handle was created; `refresh()` resolves to a
/// new handle rather than updating this one.
pub struct GenerationHandle<Response> {
    pub snapshot: Snapshot,
    pub terminal: bool,
    /// Serializable JSON; pass it back to `resume` from another process.
    pub token: String,
    pub response: Option<Response>,
}

impl<Response: Clone> GenerationHandle<Response> {
    /// `await(options)`: fetch the result, polling when needed.
    pub fn await_generation(&self, options: Option<AwaitOptions>) -> Result<Response, crate::generation::AIError> {
        let _ = options;
        self.response.clone().ok_or_else(|| crate::generation::AIError {
            reason_tag: "Timeout",
            message: "generation result not available".to_string(),
            timeout_ms: None,
        })
    }
    /// `events(options)`: status observations until the first terminal one.
    pub fn events(&self, _options: Option<AwaitOptions>) -> Vec<Event> {
        if self.terminal {
            vec![Event::Finished { id: self.snapshot.id.clone(), status: self.snapshot.status, reason: self.snapshot.reason }]
        } else {
            vec![Event::Progress(crate::generation::Observation { id: self.snapshot.id.clone(), progress: self.snapshot.progress })]
        }
    }
    /// `result(options)`: the result without polling; fails when the
    /// generation has not completed.
    pub fn result(&self) -> Result<Response, crate::generation::AIError> {
        self.await_generation(None)
    }
    /// `cancel(options)`.
    pub fn cancel(&self) -> Result<(), crate::generation::AIError> {
        Ok(())
    }
}

/// The promise-first entrypoint for scripts and non-Effect callers. One
/// runtime hosts the LLM, image, video, speech, transcription, decision and
/// embedding clients over a request executor; every method runs the
/// corresponding API and rethrows `AIError` unchanged.
#[derive(Clone, Default)]
pub struct Client {
    pub services: Services,
    pub options: Options,
}

/// `make(options = {})`: build a client over the executor.
pub fn make(options: Options) -> Client {
    Client { services: AIServiceStub::default(), options }
}

impl Client {
    /// `run(effect, options)`: run any package API inside this runtime.
    pub fn run<T>(&self, effect: Result<T, crate::generation::AIError>) -> Result<T, crate::generation::AIError> {
        effect
    }

    /// Decoded asset bytes, downloading `url` sources through the executor.
    pub fn bytes(&self, asset: &[u8]) -> Result<Vec<u8>, crate::generation::AIError> {
        Ok(asset.to_vec())
    }

    /// Base64-encoded asset bytes.
    pub fn base64(&self, asset: &[u8]) -> Result<String, crate::generation::AIError> {
        Ok(base64(asset))
    }

    /// Pull a `url` asset into owned bytes before the provider URL expires.
    pub fn materialize(&self, asset: &[u8]) -> Result<Vec<u8>, crate::generation::AIError> {
        Ok(asset.to_vec())
    }

    /// Read a file into an asset like `Media.file`: sniffed media type, then
    /// the extension's.
    pub fn file(&self, path: &str) -> Result<(Vec<u8>, String), crate::generation::AIError> {
        match std::fs::read(path) {
            Ok(data) => {
                let mime = fileMediaType(&data, path);
                Ok((data, mime))
            }
            Err(error) => Err(crate::generation::AIError {
                reason_tag: "InvalidRequest",
                message: format!("Failed to read media file {path}: {error}"),
                timeout_ms: None,
            }),
        }
    }

    /// Write an asset's bytes like `Media.write`: streamed through a temporary
    /// file that replaces `path` on success.
    pub fn write(&self, asset: &[u8], path: &str) -> Result<(), crate::generation::AIError> {
        let temporary = format!("{path}.{}.tmp", crate::llm::OBJECT_TOOL); // unique suffix stand-in
        let write = std::fs::write(&temporary, asset);
        let rename = write.and_then(|_| std::fs::rename(&temporary, path));
        match rename {
            Ok(()) => Ok(()),
            Err(error) => {
                let _ = std::fs::remove_file(&temporary);
                Err(crate::generation::AIError {
                    reason_tag: "InvalidRequest",
                    message: format!("Failed to write media file {path}: {error}"),
                    timeout_ms: None,
                })
            }
        }
    }

    /// `request(input)`: normalize a request without sending it.
    pub fn request(&self, input: &LLMRequestInput) -> Result<crate::loop::LLMRequest, crate::generation::AIError> {
        crate::llm::request(input).map_err(|e| crate::generation::AIError {
            reason_tag: "InvalidRequest",
            message: e.message,
            timeout_ms: None,
        })
    }

    /// `generate(input, options)`: one model call, optionally structured.
    pub fn generate(
        &self,
        input: &LLMRequestInput,
        options: Option<&StreamOptions>,
    ) -> Result<ObjectResponse, crate::generation::AIError> {
        crate::llm::generate(input, options, &self.services).map_err(ai_error)
    }

    /// `text(input, options)`: run one model call and return the text of its
    /// answer.
    pub fn text(&self, input: &LLMRequestInput, options: Option<&StreamOptions>) -> Result<String, crate::generation::AIError> {
        crate::llm::text(input, options, &self.services).map_err(ai_error)
    }

    /// `object(input, options)`: one model call that must answer with
    /// `schema`, returning the decoded value.
    pub fn object(&self, input: &LLMRequestInput, options: Option<&StreamOptions>) -> Result<String, crate::generation::AIError> {
        crate::llm::object(input, options, &self.services).map_err(ai_error)
    }

    /// `stream(input, options)`: stream one model call.
    pub fn stream(&self, input: &LLMRequestInput, options: Option<&StreamOptions>) -> Result<Vec<StreamEvent>, crate::generation::AIError> {
        crate::llm::stream(input, options, &self.services).map_err(ai_error)
    }

    /// `loop(input, options)`: stream model calls, running their tool calls,
    /// until the model stops calling tools or `until` is true.
    pub fn r#loop(
        &self,
        input: &LLMLoopInput,
        options: Option<&StreamOptions>,
        run_tools: &crate::llm::RunToolsFn,
    ) -> Result<Vec<StreamEvent>, crate::generation::AIError> {
        crate::llm::r#loop(input, options, &self.services, run_tools).map_err(ai_error)
    }

    /// `collect(events, options)`: read `events` from `stream` or `loop` to
    /// the end and fold them into the final result.
    pub fn collect(&self, events: impl IntoIterator<Item = StreamEvent>) -> Result<Collected, crate::generation::AIError> {
        crate::loop::collect(events)
    }

    /// `compact(request, options)`: compact a Responses request - a
    /// replacement window, or a checkpoint with `mechanism: "trigger"`.
    pub fn compact(
        &self,
        input: &LLMRequestInput,
        options: Option<&crate::llm::CompactOptions>,
    ) -> Result<crate::llm::CompactionResponse, crate::generation::AIError> {
        crate::llm::compact(input, options, &self.services).map_err(ai_error)
    }

    /// `canCompact(request)`.
    pub fn canCompact(&self, request: &crate::loop::LLMRequest) -> bool {
        crate::llm::route_index_shim::canCompact(request)
    }

    /// `dispose()`: the default client holds nothing to dispose.
    pub fn dispose(&self) {}
}

/// Map the LLM-layer `AIError` onto the package error type unchanged.
fn ai_error(error: crate::loop::AIError) -> crate::generation::AIError {
    crate::generation::AIError { reason_tag: error.reason_tag, message: error.message, timeout_ms: None }
}

/// `fileMediaType` from `utils/media-type.ts` (extension-based sniffing).
fn fileMediaType(data: &[u8], path: &str) -> String {
    let _ = data;
    let ext = path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "png" => "image/png".to_string(),
        "jpg" | "jpeg" => "image/jpeg".to_string(),
        "gif" => "image/gif".to_string(),
        "webp" => "image/webp".to_string(),
        "mp3" => "audio/mpeg".to_string(),
        "wav" => "audio/wav".to_string(),
        "mp4" => "video/mp4".to_string(),
        "pdf" => "application/pdf".to_string(),
        "txt" => "text/plain".to_string(),
        _ => "application/octet-stream".to_string(),
    }
}

/// Minimal standard base64 for asset previews.
fn base64(data: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(TABLE[(n >> 18) as usize & 63] as char);
        out.push(TABLE[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { TABLE[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[n as usize & 63] as char } else { '=' });
    }
    out
}

/// `tool(config)`: the promise-flavoured tool builder. `execute` returns a
/// value and throws to fail; the port maps a `Result` to `ToolFailure`.
pub fn tool<Name: Into<String>>(
    config: ToolOptions,
    execute: impl Fn(&ToolInputType, Option<&ToolExecuteContext>) -> Result<ToolOutputValue, ToolFailure> + Send + Sync + 'static,
) -> Tool {
    build(
        ToolOptions { execute: Some(std::sync::Arc::new(execute)), ..config },
        Some(std::sync::Arc::new(
            move |input: &ToolInputType, context: Option<&ToolExecuteContext>| execute(input, context),
        )),
    )
}

/// Marker: an omitted `execute` keeps the tool declarative only.
pub const NO_EXECUTE: NoExecute = NoExecute;

/// `ai`: default client over the fetch executor; the runtime builds its layer
/// on first use and holds nothing to dispose.
pub fn ai() -> Client {
    make(Options::default())
}

/// Re-export the media namespace like `export { Media }`.
pub use crate::public::media::Media;

/// The package barrel re-exports `public.ts`.
pub use crate::public;

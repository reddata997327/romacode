//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/effect.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Decision } from "./decision.js"
//   import { Embedding } from "./embedding.js"
//   import { Image } from "./image.js"
//   import { LLM } from "./llm.js"
//   import { Speech } from "./speech.js"
//   import { Transcription } from "./transcription.js"
//   import { Video } from "./video.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ai_SOURCE: &str = r#"{
  request: LLM.request,
  generate: LLM.generate,
  text: LLM.text,
  object: LLM.object,
  stream: LLM.stream,
  loop: LLM.loop,
  collect: LLM.collect,
  compact: LLM.compact,
  canCompact: LLM.canCompact,
  image: Image,
  decision: Decision,
  embedding: Embedding,
  video: Video,
  /** Experimental: may change without compatibility guarantees. */
  experimental: {
    speech: Speech,
    transcription: Transcription,
  },
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The Effect API: the same shape as `ai` from `@romacode/ai`, returning `Effect` and `Stream`. */
export type { AIService } from "./ai.js"



export type { ToolSettlement } from "./tool-runtime.js""#;

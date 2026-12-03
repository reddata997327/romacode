//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/embedding.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import { AI } from "./ai.js"
//   import type { Execute } from "./embedding-client.js"
//   import { Media } from "./media.js"
//   import { tryRequest } from "./media-model.js"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const EmbeddingValue_SOURCE: &str = r#"Schema.Union([Schema.String, Media.AssetSchema])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type EmbeddingValue = String /* Schema.Schema.Type<typeof EmbeddingValue> */; // original: type EmbeddingValue = Schema.Schema.Type<typeof EmbeddingValue>
pub type EmbeddingValueInput = String /* string | Exclude<Media.Input, string> */; // original: type EmbeddingValueInput = string | Exclude<Media.Input, string>
#[derive(Debug, Clone, PartialEq)]
pub enum EmbeddingInputType {
    Query,
    Document,
}
impl EmbeddingInputType {
    pub fn as_str(&self) -> &'static str {
        match self {
            EmbeddingInputType::Query => "query",
            EmbeddingInputType::Document => "document",
        }
    }
}
pub type EmbeddingOptions = String /* Record<string, unknown> */; // original: type EmbeddingOptions = Record<string, unknown>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EmbeddingModelRoute {
    pub id: String,
    pub request: String /* EmbeddingRequest<EmbeddingModel<Options>>, */,
    pub execute: String /* Execute, */,
}
#[derive(Debug, Clone, Default)]
pub struct EmbeddingModel {
}

impl EmbeddingModel {
    pub fn new(_input: String /* EmbeddingModel.Input<Options> */) -> Self {
        Default::default()
    }

}
pub const EmbeddingModelSchema_SOURCE: &str = r#"Schema.declare(
  (value): value is EmbeddingModel => value instanceof EmbeddingModel,
  { expected: "Embedding.Model" },
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type EmbeddingModelOptions = String /* Model extends EmbeddingModel<infer Options> ? Options : never */; // original: type EmbeddingModelOptions = Model extends EmbeddingModel<infer Options> ? Options : never
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EmbeddingRequest {
    pub values: String /* ReadonlyArray<EmbeddingValue> */,
    pub dimensions: Option<f64>,
    pub inputType: Option<EmbeddingInputType>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EmbeddingRequestInput {
    pub values: String /* ReadonlyArray<EmbeddingValueInput> */,
    pub dimensions: Option<f64>,
    pub inputType: Option<EmbeddingInputType>,
}
#[derive(Debug, Clone, Default)]
pub struct EmbeddingUsage {
}

impl EmbeddingUsage {
}
#[derive(Debug, Clone, Default)]
pub struct EmbeddingResponse {
}

impl EmbeddingResponse {
}
pub const request_SOURCE: &str = r#"<const Model extends EmbeddingModel>(
  input: EmbeddingRequestInput<Model>,
): EmbeddingRequest<Model> => ({
  ...input,
  values: input.values.map((value) => (typeof value === "string" ? value : Media.make(value))),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns Effect.Effect<EmbeddingResponse, AIError, AI.Service>).
pub fn generate(_input: String /* EmbeddingRequestInput<Model> */) {
    // return tryRequest(() => {
    //     const normalized = request(input)
    //     validate(normalized)
    //     return normalized
    //   }).pipe(Effect.flatMap((request) => AI.Service.use((ai) => ai.embedding.generate(request))))
}
pub const Embedding_SOURCE: &str = r#"{
  request,
  generate,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// ---------------------------------------------------------------------------
// Input
// ---------------------------------------------------------------------------

/** One value to embed: text, or a media asset for hosts that embed images, audio or documents. */
/** A string is always text; media is an `Asset` or plain bytes or a URL, normalized with `Media.make`. */
/**
 * What the vectors are for: a search `query`, or a `document` stored to be searched. Hosts without such a field embed
 * both the same way and ignore it.
 */
// ---------------------------------------------------------------------------
// Model
// ---------------------------------------------------------------------------

/** What an embedding model's route does; `EmbeddingRoute.make(...).model(...)` builds one from a protocol. */




export namespace EmbeddingModel {
  export interface Input<Options extends EmbeddingOptions = EmbeddingOptions> {
    readonly id: ModelID
    readonly provider: ProviderID
    readonly route: EmbeddingModelRoute<Options>
    readonly transport?: TransportOptions
    readonly providerOptions?: ProviderOptions
  }

  export interface MakeInput<Options extends EmbeddingOptions = EmbeddingOptions>
    extends Omit<Input<Options>, "id" | "provider"> {
    readonly id: string | ModelID
    readonly provider: string | ProviderID
  }
}

// ---------------------------------------------------------------------------
// Request and response
// ---------------------------------------------------------------------------

const EmbeddingRequestSchema = Schema.Struct({
  model: EmbeddingModelSchema,
  values: Schema.Array(EmbeddingValue).pipe(
    Schema.refine((x): x is typeof x => x.length > 0, { message: "Embedding values must not be empty" }),
  ),
  dimensions: Schema.optional(Schema.Int.check(Schema.isGreaterThan(0))),
  inputType: Schema.optional(Schema.Literals(["query", "document"])),
  providerOptions: Schema.optional(ProviderOptions),
})

/** A normalized embedding request, the plain object `ai.embedding.request(...)` returns. */


/** Input accepted by `ai.embedding.request` and `generate`. An `EmbeddingRequest` is also a valid input. */


/** What embedding hosts report; their raw usage stays in the response's `providerMetadata`. */
) {}

) {}

// ---------------------------------------------------------------------------
// Call API
// ---------------------------------------------------------------------------

/** Normalize embedding request input into a plain `EmbeddingRequest`; non-string values become `Media.Asset`s. */
const validate = Schema.decodeUnknownSync(EmbeddingRequestSchema)"#;

//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/utils/open-responses-options.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { ReasoningEffort, ReasoningEfforts, type LLMRequest } from "../../schema/index.js"
//   import { lenient, ProviderShared } from "../shared.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const TextVerbosities: Vec<&str> = vec!["low", "medium", "high"];
pub type TextVerbosity = String /* (typeof TextVerbosities)[number] | (string & {}) */; // original: type TextVerbosity = (typeof TextVerbosities)[number] | (string & {})
pub const TextVerbosity_SOURCE: &str = r#"ProviderShared.knownString<(typeof TextVerbosities)[number]>()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ResponseIncludables: Vec<&str> = vec!["file_search_call.results", "web_search_call.results", "web_search_call.action.sources", "message.input_image.image_url", "computer_call_output.output.image_url", "code_interpreter_call.outputs", "reasoning.encrypted_content", "message.output_text.logprobs"];
pub type ResponseIncludable = String /* (typeof ResponseIncludables)[number] | (string & {}) */; // original: type ResponseIncludable = (typeof ResponseIncludables)[number] | (string & {})
pub const ServiceTiers: Vec<&str> = vec!["auto", "default", "flex", "priority"];
pub type ServiceTier = String /* (typeof ServiceTiers)[number] | (string & {}) */; // original: type ServiceTier = (typeof ServiceTiers)[number] | (string & {})
pub const ServiceTier_SOURCE: &str = r#"ProviderShared.knownString<(typeof ServiceTiers)[number]>()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Truncations: Vec<&str> = vec!["auto", "disabled"];
pub type Truncation = String /* (typeof Truncations)[number] */; // original: type Truncation = (typeof Truncations)[number]
pub const TextVerbositySchema_SOURCE: &str = r#"TextVerbosity"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ResponseIncludableSchema_SOURCE: &str = r#"ProviderShared.knownString<(typeof ResponseIncludables)[number]>()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ServiceTierSchema_SOURCE: &str = r#"ServiceTier"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const TruncationSchema_SOURCE: &str = r#"Schema.Literals(Truncations)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const AllowedTools_SOURCE: &str = r#"Schema.Struct({
  toolNames: Schema.Array(Schema.String),
  mode: Schema.optional(Schema.Literals(["auto", "none", "required"])),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type AllowedTools = String /* typeof AllowedTools.Type */; // original: type AllowedTools = typeof AllowedTools.Type
pub const StreamOptions_SOURCE: &str = r#"Schema.Struct({
  includeObfuscation: Schema.optional(Schema.Boolean),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Options_SOURCE: &str = r#"Schema.Struct({
  store: lenient(Schema.Boolean),
  metadata: lenient(Schema.Record(Schema.String, Schema.String)),
  safetyIdentifier: lenient(Schema.String),
  streamOptions: lenient(StreamOptions),
  topLogprobs: lenient(Schema.Int.check(Schema.isBetween({ minimum: 0, maximum: 20 }))),
  reasoningEffort: lenient(ReasoningEffort),
  reasoningSummary: lenient(Schema.Literals(["auto", "concise", "detailed"])),
  include: lenient(Schema.Array(ResponseIncludableSchema)),
  textVerbosity: lenient(TextVerbositySchema),
  serviceTier: lenient(ServiceTierSchema),
  truncation: lenient(TruncationSchema),
  allowedTools: lenient(AllowedTools),
  maxToolCalls: lenient(Schema.Int),
  parallelToolCalls: lenient(Schema.Boolean),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Options = String /* typeof Options.Type */; // original: type Options = typeof Options.Type
pub type Resolved = String /* Omit<Options, "allowedTools"> & {
  readonly allowedTools?: AllowedTools & { readonly mode: NonNullable<AllowedTools["mode"]> }
} */; // original: type Resolved = Omit<Options, "allowedTools"> & {
  readonly allowedTools?: AllowedTools & { readonly mode: NonNullable<AllowedTools["mode"]> }
}
pub const resolve_SOURCE: &str = r#"(request: LLMRequest): Resolved => {
  const input = decodeOptions(request.providerOptions ?? {})
  return {
    ...input,
    include: input.include?.length ? input.include : undefined,
    allowedTools:
      input.allowedTools && input.allowedTools.toolNames.length > 0
        ? { ...input.allowedTools, mode: input.allowedTools.mode ?? "auto" }
        : undefined,
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export { ReasoningEffort, ReasoningEfforts }

// Malformed options are dropped one at a time so a bad `topLogprobs` cannot discard `store` or `reasoningEffort`.
const decodeOptions = Schema.decodeUnknownSync(Options)"#;

//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/openai-options.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { mergeProviderOptions, type ProviderOptions } from "../schema/index.js"
//   import type { Options, ResponseIncludable, ServiceTier } from "../protocols/utils/open-responses-options.js"
//   import type { ContextManagement, ReasoningContext, ReasoningMode } from "../protocols/openai-responses.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type OpenAIResponseIncludable = ResponseIncludable; // original: type OpenAIResponseIncludable = ResponseIncludable
pub type OpenAIServiceTier = String /* ServiceTier | "scale" | "fast" | "ultrafast" */; // original: type OpenAIServiceTier = ServiceTier | "scale" | "fast" | "ultrafast"
pub type OpenAIOptionsInput = String /* Omit<Options, "serviceTier"> & {
  /** Advanced in-band compaction. The caller owns checkpoint persistence and recovery. 
  readonly contextManagement?: ContextManagement
  readonly reasoningMode?: ReasoningMode
  readonly reasoningContext?: ReasoningContext
  readonly serviceTier?: OpenAIServiceTier
  readonly [key: string]: unknown
} */; // original: type OpenAIOptionsInput = Omit<Options, "serviceTier"> & {
  /** Advanced in-band compaction. The caller owns checkpoint persistence and recovery. 
  readonly contextManagement?: ContextManagement
  readonly reasoningMode?: ReasoningMode
  readonly reasoningContext?: ReasoningContext
  readonly serviceTier?: OpenAIServiceTier
  readonly [key: string]: unknown
}
pub type OpenAIProviderOptionsInput = OpenAIOptionsInput; // original: type OpenAIProviderOptionsInput = OpenAIOptionsInput
pub const gpt5DefaultOptions_SOURCE: &str = r#"(modelID: string): ProviderOptions | undefined => {
  const id = modelID.toLowerCase()
  if (!id.includes("gpt-5") || id.includes("gpt-5-chat") || id.includes("gpt-5-pro")) return undefined
  return openAIProviderOptions({
    reasoningEffort: "medium",
    reasoningSummary: "auto",
    // GPT-5 reasoning models are configured stateless (`store: false`) by
    // `openAIDefaultOptions` below, so the only way a follow-up turn can
    // carry reasoning state is via the encrypted reasoning include. Without
    // this, callers using the default model facade get reasoning summaries
    // they cannot replay statelessly.
    include: ["reasoning.encrypted_content"],
  })
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const openAIDefaultOptions_SOURCE: &str = r#"(modelID: string): ProviderOptions | undefined =>
  mergeProviderOptions(openAIProviderOptions({ store: false }), gpt5DefaultOptions(modelID))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const withOpenAIOptions_SOURCE: &str = r#"<Options extends { readonly providerOptions?: ProviderOptions }>(
  modelID: string,
  options: Options,
): Omit<Options, "providerOptions"> & { readonly providerOptions?: ProviderOptions } => {
  return {
    ...options,
    providerOptions: mergeProviderOptions(openAIDefaultOptions(modelID), options.providerOptions),
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Mirrors OpenAI's `ResponseIncludable` union from the official SDK. Keep this
// in lockstep with `openai-node/src/resources/responses/responses.ts`.
// Mirrors OpenAI's `ServiceTier` union from the official SDK.
const definedEntries = (input: Record<string, unknown>) =>
  Object.entries(input).filter((entry) => entry[1] !== undefined)

const openAIProviderOptions = (options: OpenAIOptionsInput | undefined): ProviderOptions | undefined => {
  const result = Object.fromEntries(
    definedEntries({
      store: options?.store,
      reasoningEffort: options?.reasoningEffort,
      reasoningSummary: options?.reasoningSummary,
      include: options?.include,
      textVerbosity: options?.textVerbosity,
      serviceTier: options?.serviceTier,
    }),
  )
  if (Object.keys(result).length === 0) return undefined
  return result
}"#;

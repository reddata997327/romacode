//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/generation-options.types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Types } from "effect"
//   import type { GenerationOptionsFields } from "../src/effect.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type SameShape = String /* Assert<Exact<GenerationOptionsFields, PreviousGenerationOptionsFields>> */; // original: type SameShape = Assert<Exact<GenerationOptionsFields, PreviousGenerationOptionsFields>>
pub type SameMutableShape = String /* Assert<
  Exact<Types.DeepMutable<GenerationOptionsFields>, Types.DeepMutable<PreviousGenerationOptionsFields>>
> */; // original: type SameMutableShape = Assert<
  Exact<Types.DeepMutable<GenerationOptionsFields>, Types.DeepMutable<PreviousGenerationOptionsFields>>
>

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The shape before `GenerationOptionsFields` was derived from the `GenerationOptions` schema. Plugins see it.
interface PreviousGenerationOptionsFields {
  readonly maxTokens?: number
  readonly temperature?: number
  readonly topP?: number
  readonly topK?: number
  readonly frequencyPenalty?: number
  readonly presencePenalty?: number
  readonly seed?: number
  readonly stop?: ReadonlyArray<string>
}

// Unlike mutual assignability, this also tells readonly and optional modifiers apart.
type Exact<A, B> = (<T>() => T extends A ? 1 : 2) extends <T>() => T extends B ? 1 : 2 ? true : false
type Assert<T extends true> = T"#;

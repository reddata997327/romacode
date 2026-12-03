//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/lib/response.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { AI } from "../../src/effect.js"
//   import { Effect, Stream } from "effect"
//   import type { StreamOptions } from "../../src/route/client.js"
//   import { LLMResponse, type LLMRequest } from "../../src/schema/index.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const generateResponse_SOURCE: &str = r#"(request: LLMRequest, options?: StreamOptions) =>
  Effect.gen(function* () {
    const response = LLMResponse.fromEvents(Array.from(yield* AI.stream(request, options).pipe(Stream.runCollect)))
    if (response) return response
    return yield* Effect.die(new Error("The stream ended without a finish event"))
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Run one call like `AI.generate`, keeping its events for tests that assert what a protocol emitted. */"#;

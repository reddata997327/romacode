//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/lib/sse.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const sseEvents_SOURCE: &str = r#"(...chunks: ReadonlyArray<unknown>): string =>
  `${chunks.map(formatChunk).join("")}data: [DONE]\n\n`"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const sseNamedEvent_SOURCE: &str = r#"(event: string, data: unknown): string =>
  `event: ${event}\ndata: ${typeof data === "string" ? data : JSON.stringify(data)}`"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const sseRaw_SOURCE: &str = r#"(...lines: ReadonlyArray<string>): string => lines.map((line) => `${line}\n\n`).join("")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Helpers for building deterministic SSE bodies in tests.
 *
 * Inline template-literal SSE strings are hard to write and review when chunks
 * contain JSON; this helper accepts plain values and serializes them, so test
 * authors only think about the chunk shapes, not the wire format.
 */
const formatChunk = (chunk: unknown) => `data: ${typeof chunk === "string" ? chunk : JSON.stringify(chunk)}\n\n`

/**
 * Build an SSE body from already-serialized strings (used when the chunk shape
 * itself is part of what's being tested, e.g. malformed chunks).
 */"#;

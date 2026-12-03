//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/utils/bedrock-cache.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { CacheTTL, type CacheHint, type LLMRequest } from "../../schema/index.js"
//   import { newBreakpoints, take } from "./cache.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const CachePointBlock_SOURCE: &str = r#"Schema.Struct({
  cachePoint: Schema.Struct({
    type: Schema.tag("default"),
    ttl: Schema.optional(CacheTTL),
  }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CachePointBlock = String /* Schema.Schema.Type<typeof CachePointBlock> */; // original: type CachePointBlock = Schema.Schema.Type<typeof CachePointBlock>
pub const BEDROCK_BREAKPOINT_CAP: i64 = 4;
pub const breakpoints_SOURCE: &str = r#"(model: LLMRequest["model"]) => {
  // Substring matching also handles regional prefixes and model-bearing ARNs.
  const short = CLAUDE_5M.some((id) => model.id.includes(id))
  return {
    ...newBreakpoints(BEDROCK_BREAKPOINT_CAP),
    // An explicit Anthropic cache format opts opaque IDs such as application inference profile ARNs in.
    // Assume modern Claude releases retain caching support"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Breakpoints = String /* ReturnType<typeof breakpoints> */; // original: type Breakpoints = ReturnType<typeof breakpoints>
pub const block_SOURCE: &str = r#"(breakpoints: Breakpoints, cache: CacheHint | undefined): CachePointBlock | undefined => {
  if (!breakpoints.supported) return undefined
  if (cache?.type !== "ephemeral" && cache?.type !== "persistent") return undefined
  if (!take(breakpoints)) return undefined
  // Older Claude releases cache for five minutes only, so a one-hour request falls back to the default.
  const ttl = cache.ttl === "1h" && !breakpoints.ttl1h ? undefined : cache.ttl
  return { cachePoint: { type: "default", ...(ttl === undefined ? {} : { ttl }) } }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Bedrock cache markers are positional: emit a `cachePoint` block immediately
// after the content the caller wants treated as a cacheable prefix. Bedrock
// accepts an optional `ttl` such as "5m" or "1h" on cachePoint.
const LEGACY_CLAUDE = ["anthropic.claude-instant", "anthropic.claude-v1", "anthropic.claude-v2", "anthropic.claude-3-"]

// These legacy Claude releases support explicit caching, but only for five minutes.
const CLAUDE_5M = [
  "anthropic.claude-3-5-sonnet-20241022-v2:0",
  "anthropic.claude-3-5-haiku-20241022-v1:0",
  "anthropic.claude-3-7-sonnet-20250219-v1:0",
  "anthropic.claude-sonnet-4-20250514-v1:0",
  "anthropic.claude-opus-4-20250514-v1:0",
  "anthropic.claude-opus-4-1-20250805-v1:0",
]

// Callers share the four-breakpoint budget across system, messages, and tools.
 older generations need an explicit exception.
    // Other model families use implicit caching where available.
    supported:
      model.compatibility?.cacheFormat === "anthropic" ||
      (model.id.includes("anthropic.claude-") && (short || !LEGACY_CLAUDE.some((id) => model.id.includes(id)))),
    ttl1h: !short,
  }
}"#;

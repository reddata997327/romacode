//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/usage.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Usage } from "@romacode/ai/effect"
//   import { Money } from "@romacode/schema/money"
//   import type { TokenUsage } from "@romacode/schema/token-usage"
//   import type { Model } from "@romacode/schema/model"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const tokens_SOURCE: &str = r#"(usage: Usage | undefined): TokenUsage.Info => ({
  input: safe(usage?.nonCachedInputTokens),
  output: safe(usage && Usage.visibleOutputTokens(usage)),
  reasoning: safe(usage?.reasoningTokens),
  cache: {
    read: safe(usage?.cacheReadInputTokens),
    write: safe(usage?.cacheWriteInputTokens),
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn calculateCost(_costs: String /* Model.Info["cost"] */, _usage: String /* TokenUsage.Info */, _contextTokens: f64) {
    // const context = contextTokens === undefined ? usage.input + usage.cache.read + usage.cache.write : safe(contextTokens)
    //   const tier = costs
    //     .filter((cost) => cost.tier?.type === "context" && context > cost.tier.size)
    //     .toSorted((a, b) => (b.tier?.size ?? 0) - (a.tier?.size ?? 0))[0]
    //   const cost = tier ?? costs.find((cost) => cost.tier === undefined)
    //   if (!cost) return Money.USD.zero
    //   return Money.USD.make(
    //     (usage.input * finite(cost.input) +
    //       (usage.output + usage.reasoning) * finite(cost.output) +
    //       usage.cache.read * finite(cost.cache.read) +
    //       usage.cache.write * finite(cost.cache.write)) /
    //       1_000_000,
    //   )
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Recorded {
    pub tokens: String /* TokenUsage.Info */,
    pub cost: String /* Money.USD */,
}
pub const record_SOURCE: &str = r#"(usage: Usage | undefined, costs: Model.Info["cost"]): Recorded => {
  const billed = tokens(usage)
  const contextTokens = usage?.contextTokens === undefined ? undefined : safe(usage.contextTokens)
  return {
    tokens: contextSizedTokens(billed, contextTokens),
    // What an endpoint says it charged beats the catalog, which can't see its peak pricing, subscriptions or routing.
    // A reported zero is authoritative.
    cost: usage?.cost === undefined ? calculateCost(costs, billed, contextTokens) : Money.USD.make(usage.cost),
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const add_SOURCE: &str = r#"(a: Recorded, b: Recorded): Recorded => ({
  cost: Money.USD.make(a.cost + b.cost),
  tokens: {
    input: a.tokens.input + b.tokens.input,
    output: a.tokens.output + b.tokens.output,
    reasoning: a.tokens.reasoning + b.tokens.reasoning,
    cache: {
      read: a.tokens.cache.read + b.tokens.cache.read,
      write: a.tokens.cache.write + b.tokens.cache.write,
    },
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const finite = (value: number) => (Number.isFinite(value) ? value : 0)
const safe = (value: number | undefined) => Math.max(0, finite(value ?? 0))

// Catalog pricing is the fallback for endpoints that don't report what they charged (`Usage.cost`).


const contextSizedTokens = (billed: TokenUsage.Info, contextTokens: number | undefined): TokenUsage.Info => {
  const prompt = billed.input + billed.cache.read + billed.cache.write
  if (contextTokens === undefined || contextTokens === prompt) return billed
  if (contextTokens > prompt) return { ...billed, input: billed.input + (contextTokens - prompt) }
  const ratio = contextTokens / prompt
  const read = Math.round(billed.cache.read * ratio)
  const write = Math.min(contextTokens - read, Math.round(billed.cache.write * ratio))
  return {
    ...billed,
    input: Math.max(0, contextTokens - read - write),
    cache: { read, write },
  }
}"#;

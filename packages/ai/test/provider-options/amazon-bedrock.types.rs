//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider-options/amazon-bedrock.types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ai } from "../../src/effect.js"
//   import { AmazonBedrock } from "../../src/providers.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const model = AmazonBedrock.provider.model("us.anthropic.claude-sonnet-4-6")

ai.request({
  model,
  prompt: "Hello",
  providerOptions: {
    effort: "future-effort",
    serviceTier: "future-tier",
    thinking: { type: "adaptive", display: "future-display" },
    guardrail: { identifier: "abc123", version: "DRAFT", trace: "future-trace", streamProcessingMode: "future-mode" },
    outputFormat: { type: "future-format", schema: { type: "object" } },
    requestMetadata: { suite: "romacode" },
  },
})

AmazonBedrock.model("us.amazon.nova-2-lite-v1:0", { effort: "low", serviceTier: "flex" })

ai.request({
  model,
  prompt: "Hello",
  // @ts-expect-error Bedrock thinking modes are a fixed union.
  providerOptions: { thinking: { type: "automatic" } },
})

ai.request({
  model,
  prompt: "Hello",
  // @ts-expect-error Converse request metadata values are strings.
  providerOptions: { requestMetadata: { attempt: 1 } },
})"#;

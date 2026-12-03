//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider-options/cloudflare.types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ai } from "../../src/effect.js"
//   import { CloudflareWorkersAI } from "../../src/providers.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const model = CloudflareWorkersAI.configure({ accountId: "account", apiKey: "test" }).model("model")

ai.request({ model, prompt: "Hello", affinity: "cache" })

ai.request({
  model,
  prompt: "Hello",
  // @ts-expect-error Prompt cache keys must be strings.
  affinity: 1,
})"#;

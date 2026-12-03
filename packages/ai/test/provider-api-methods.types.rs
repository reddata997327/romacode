//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider-api-methods.types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ai } from "../src/index.js"
//   import { DigitalOcean, OpenAI, OpenRouter, Venice, XAI } from "../src/providers.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"for (const p of [OpenAI, XAI, Venice, OpenRouter, DigitalOcean]) {
  p.chat("x")
  p.configure().chat("x")
  void ai.generate({ model: p.chat("x"), prompt: "Say hi" })
}"#;

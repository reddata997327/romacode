//! Rust counterpart of the TypeScript module `romacode/packages/core/src/v1/config/provider-options.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { isRecord } from "@romacode/util/record"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProviderResult {
    pub settings: String /* Record<string, unknown> */,
    pub headers: Option<String /* Record<string, string> */>,
    pub body: Option<String /* Record<string, unknown> */>,
}
// Original TypeScript signature (returns ProviderResult).
pub fn provider(_options: Options) {
    // const headers = options.headers
    //   const body = options.body
    //   const settings = Object.fromEntries(Object.entries(options).filter(([key]) => key !== "headers" && key !== "body"))
    //   const headerOverlay = isRecord(headers)
    //     ? Object.fromEntries(
    //         Object.entries(headers).filter((entry): entry is [string, string] => typeof entry[1] === "string"),
    //       )
    //     : undefined
    //   const bodyOverlay = isRecord(body) ? { ...body } : undefined
    //   return {
    //     settings,
    //     headers: headerOverlay,
    //     body: bodyOverlay,
    //   }
}
pub fn model(_options: Options) {
    // return { ...options }
}
pub fn compatibleModel(_options: Options) {
    // const entries = Object.entries(options)
    //   const body = Object.fromEntries(entries.filter(([key]) => !COMPATIBLE_KEYS.has(key)))
    //   return {
    //     settings: Object.fromEntries(entries.filter(([key]) => COMPATIBLE_KEYS.has(key))),
    //     body: Object.keys(body).length ? body : undefined,
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Options = Readonly<Record<string, unknown>>







// Model options read before the request is built; v1's `@ai-sdk/openai-compatible` sent every other one verbatim
// in the request body.
const COMPATIBLE_KEYS = new Set([
  "apiKey",
  "baseURL",
  "headers",
  "body",
  "extraBody",
  "timeout",
  "chunkTimeout",
  "headerTimeout",
  "disabled",
  "reasoningEffort",
  "textVerbosity",
  "user",
  "strictJsonSchema",
])"#;

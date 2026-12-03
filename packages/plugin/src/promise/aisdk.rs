//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/promise/aisdk.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { LanguageModelV3 } from "@ai-sdk/provider"
//   import type { Model } from "@romacode/schema/model"
//   import type { ModelHooks } from "./registration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct AISDKHooks {
    pub sdk: String /* { */,
    pub model: String /* Model.Info */,
    pub package: String,
    pub options: String /* Record<string, any> */,
    pub language: String /* { */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AISDKDomain {
    pub hook: String /* ModelHooks<AISDKHooks> */,
}

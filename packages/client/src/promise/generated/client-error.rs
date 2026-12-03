//! Rust counterpart of the TypeScript module `romacode/packages/client/src/promise/generated/client-error.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ClientErrorReason = String /* | "Transport"
  | "UnexpectedStatus"
  | "UnsupportedContentType"
  | "MalformedResponse"
  | "SseEventTooLarge" */; // original: type ClientErrorReason = | "Transport"
  | "UnexpectedStatus"
  | "UnsupportedContentType"
  | "MalformedResponse"
  | "SseEventTooLarge"
#[derive(Debug, Clone, Default)]
pub struct ClientError {
}

impl ClientError {
    pub fn new(_readonly_reason__ClientErrorReason: String, _options: String /* ErrorOptions & { readonly detail?: string | null } */) -> Self {
        Default::default()
    }

}

//! Rust counterpart of the TypeScript module `romacode/packages/core/src/effect/client-tls/client-tls.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tls {
    pub cert: String,
    pub key: String,
    pub passphrase: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sender {
    pub fetch: String /* typeof globalThis.fetch */,
    pub init: String /* Record<string, unknown> */,
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** PEM client certificate and private key, with the passphrase of an encrypted key. */


/** The `fetch` and request options that present a client certificate on this runtime. */"#;

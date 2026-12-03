//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.4/fixture.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Route } from "../../lib/fake-server"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct OpenapiItem {
    pub path: String,
    pub json: String,
}

pub fn openapi() -> Vec<OpenapiItem> {
    vec![
        OpenapiItem { path: "/openapi.json", json: "{\"paths\": {\"/api/session\": {\"parameters\": [], \"get\": {\"operationId\": \"session.list\"}}, \"/api/session/{sessionID}\": {\"get\": {\"operationId\": \"session.get\"}, \"delete\": {\"operationId\": \"session.remove\"}}}}" },
    ]
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Shared routes for the C.4 `api` cases."#;

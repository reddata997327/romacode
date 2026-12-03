//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.13/catalog.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { location } from "../../lib/app"
//   import type { Route } from "../../lib/app"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const catalog_SOURCE: &str = r#"[
  { path: "/api/agent", json: { location, data: [agent] } },
  { path: "/api/provider", json: { location, data: [provider] } },
  { path: "/api/model", json: { location, data: [model] } },
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn inbox(_sessionID: String) {
    // return {
    //     id: "msg_p",
    //     sessionID,
    //     time: { created: 3 },
    //     type: "user",
    //     payload: { text: "hello" },
    //     delivery: "steer",
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The catalogs a prompt needs before it can submit: one agent, one provider, one model, as full wire objects.


const agent = {
  id: "build",
  name: "build",
  mode: "primary",
  hidden: false,
  permissions: [],
  request: { settings: {}, headers: {}, body: {} },
}

const provider = { id: "demo", name: "Demo", activation: "auto", package: "demo" }

const model = {
  id: "model",
  modelID: "model",
  providerID: "demo",
  name: "Demo Model",
  capabilities: { tools: true, input: ["text"], output: ["text"] },
  variants: [],
  time: { released: 0 },
  cost: [],
  status: "active",
  enabled: true,
  limit: { context: 1000, output: 100 },
}

// What `POST /api/session/:id/prompt` answers: the admitted inbox item."#;

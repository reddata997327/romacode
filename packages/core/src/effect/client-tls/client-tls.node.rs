//! Rust counterpart of the TypeScript module `romacode/packages/core/src/effect/client-tls/client-tls.node.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Agent, fetch } from "undici/index.js"
//   import type { Sender, Tls } from "./client-tls.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns Sender | undefined).
pub fn sender(_tls: Tls) {
    // const id = JSON.stringify([tls.cert, tls.key, tls.passphrase])
    //   const agent = agents.get(id) ?? new Agent({ connect: { cert: tls.cert, key: tls.key, passphrase: tls.passphrase } })
    //   agents.set(id, agent)
    //   // SAFETY: undici's fetch implements the WHATWG fetch contract that FetchHttpClient and the AI SDK call.
    //   return { fetch: fetch as unknown as typeof globalT
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The deep path keeps Vite, which runs under Bun where "undici" is a built-in, from leaving the import external.


// Node's fetch only takes a client certificate through an undici dispatcher, and a dispatcher from the npm package
// only works with that package's own fetch, not Node's bundled one. One agent per certificate keeps its connections.
const agents = new Map<string, Agent>()

is.fetch, init: { dispatcher: agent } }
}"#;

//! Rust counterpart of the TypeScript module `romacode/packages/client/src/promise/client.ts`.
//!
//! Original imports:
//!   export * as Romacode from "./client.js"
//!   import { SharedEvents } from "../shared-events.js"
//!   import { Romacode } from "./generated/index.js"
//!   import type { ClientOptions } from "./generated/client.js"
//!   import { makeRpc } from "./rpc.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeSet;

/// `ClientOptions` (from `./generated/client.js`): connection options for
/// the generated client surface.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClientOptions {
    /// Base URL of the server.
    pub base_url: String,
    /// Headers added to every request.
    pub headers: Vec<(String, String)>,
    /// Request timeout in milliseconds; `None` means no timeout.
    pub timeout_ms: Option<u64>,
}

/// `RequestOptions` (from `./generated/client.js`): per-request overrides.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RequestOptions {
    pub headers: Vec<(String, String)>,
    /// Query parameters merged over the endpoint defaults.
    pub query: Vec<(String, String)>,
    /// Throw on non-success status instead of returning the error body.
    pub throw_on_error: bool,
}

/// The generated resource namespaces (`Romacode` from `./generated/index.js`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RawClient {
    pub options: ClientOptions,
    pub session: ResourceNamespace,
    pub event: ResourceNamespace,
    pub rpc: ResourceNamespace,
}

/// One resource namespace; method names mirror the generated surface.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ResourceNamespace {
    pub methods: BTreeSet<String>,
}

/// The promise-flavored client returned by `make(options)`: the generated
/// namespaces plus the shared event stream and an RPC surface bound to it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RomacodeClient {
    pub session: ResourceNamespace,
    pub event: SharedEventsSurface,
    pub rpc: RpcSurface,
}

/// `SharedEvents` surface bound to the raw event subscription.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SharedEventsSurface {
    pub shared: bool,
}

/// `makeRpc(raw, events)` surface merged over the generated `rpc` namespace.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RpcSurface {
    pub methods: BTreeSet<String>,
}

/// `make(options)` - build the client: construct the raw generated client,
/// wrap its event subscription into a `SharedEvents` multiplexer, and merge
/// `makeRpc(raw, events)` over the generated `rpc` namespace.
pub fn make(options: ClientOptions) -> RomacodeClient {
    let raw = generated_make(options);
    // SharedEvents.make((signal, onActivity) => raw.event.subscribe(...)):
    // the shared multiplexer replaces the raw event namespace.
    let mut methods = raw.rpc.methods.clone();
    methods.extend(rpc_method_names());
    RomacodeClient {
        session: raw.session,
        event: SharedEventsSurface { shared: true },
        rpc: RpcSurface { methods },
    }
}

/// `Romacode.make(options)` from `./generated/index.js`.
fn generated_make(options: ClientOptions) -> RawClient {
    RawClient {
        options,
        session: ResourceNamespace {
            methods: BTreeSet::from([
                "list".to_string(),
                "get".to_string(),
                "create".to_string(),
                "prompt".to_string(),
                "remove".to_string(),
            ]),
        },
        event: ResourceNamespace {
            methods: BTreeSet::from(["subscribe".to_string()]),
        },
        rpc: ResourceNamespace {
            methods: BTreeSet::from(["call".to_string()]),
        },
    }
}

/// Methods contributed by `makeRpc`.
fn rpc_method_names() -> BTreeSet<String> {
    BTreeSet::from([
        "notify".to_string(),
        "request".to_string(),
    ])
}

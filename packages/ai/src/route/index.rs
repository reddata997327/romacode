//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/route/index.ts`.
//!
// Original imports:
//   export { Route } from "./client.js"
//   export type { AnyRoute, StreamOptions, CompactMethod, CompactionOperations, CompactionRequest,
//                  CheckpointRequest, EndpointCompactOptions, TriggerCompactOptions } from "./client.js"
//   export { RequestExecutor } from "./executor.js"
//   export type { HttpMiddleware } from "./executor.js"
//   export { DecisionRoute } from "./decision.js"
//   export { EmbeddingRoute } from "./embedding.js"
//   export { Endpoint } from "./endpoint.js"
//   export { MediaRoute } from "./media.js"
//   export { MediaProtocol } from "./media-protocol.js"
//   export { Framing } from "./framing.js"
//   export { Protocol } from "./protocol.js"
//   export { HttpTransport, WebSocketTransport } from "./transport/index.js"
//   export * as Transport from "./transport/index.js"
//   export { ProviderShared } from "../protocols/shared.js"
//   export { classifyProviderFailure } from "../provider-error.js"
//   export { mergeTransport, ProtocolID, RouteID } from "../schema/index.js"
//   export { emptyInputJsonSchema } from "../tool.js"
//   export { ProviderPackage } from "../provider-package.js"
//   export type { ChannelCheckpoint, ChannelCreate, ChannelObservation, WebSocketConnection, WebSocketChannelDriver,
//                  WebSocketChannelExchange, WebSocketChannelExecution, WebSocketChannelExecutor, WebSocketConnector,
//                  WebSocketRequest } from "./transport/index.js"
// (the `Auth` and `AuthOptions` re-exports are outside this port's scope)

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// `Route` from `client.ts`.
pub use crate::route_client::{Route, StreamOptions, CompactMethod, CompactionOperations, CompactionRequest, CheckpointRequest, EndpointCompactOptions, TriggerCompactOptions};

/// `RequestExecutor` from `executor.ts`.
pub use crate::route_executor::{RequestExecutor, HttpMiddleware};

/// Modality routes.
pub use crate::route_modality::{DecisionRoute, EmbeddingRoute, MediaRoute, MediaProtocol, Endpoint};

/// Transport plumbing.
pub use crate::route_transport::{Framing, Protocol, HttpTransport, WebSocketTransport, WebSocketChannelTypes};

/// Shared protocol pieces.
pub use crate::route_shared::{ProviderShared, ProtocolID, RouteID, mergeTransport, emptyInputJsonSchema, ProviderPackage};

/// Placeholder modules mapping the barrel's re-export surface onto the local
/// crate modules.
pub mod route_client {
    /// A stream request's options.
    #[derive(Debug, Clone, Default)]
    pub struct StreamOptions;

    /// How a compact call reaches the provider.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CompactMethod {
        Endpoint,
        Trigger,
    }

    /// Which compaction operations a route supports.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CompactionOperations {
        Endpoint,
        Trigger,
        Both,
    }

    /// Endpoint compaction request: messages are replaced by a window.
    #[derive(Debug, Clone, Default)]
    pub struct CompactionRequest;

    /// Trigger compaction request: a checkpoint is created for later replay.
    #[derive(Debug, Clone, Default)]
    pub struct CheckpointRequest;

    #[derive(Debug, Clone, Default)]
    pub struct EndpointCompactOptions;

    #[derive(Debug, Clone, Default)]
    pub struct TriggerCompactOptions;

    /// `Route`: identifies a transport protocol endpoint for a model.
    #[derive(Debug, Clone, Default, PartialEq)]
    pub struct Route {
        pub protocol_id: String,
        pub route_id: String,
        pub base_url: Option<String>,
    }
}

pub mod route_executor {
    /// `HttpMiddleware` from `executor-service.ts`.
    pub type HttpMiddleware = Box<
        dyn Fn(
                &crate::fetch_middleware::HttpRequest,
                &mut dyn FnMut(&crate::fetch_middleware::HttpRequest) -> Result<crate::fetch_middleware::HttpResponse, String>,
            ) -> Result<crate::fetch_middleware::HttpResponse, String>
            + Send
            + Sync,
    >;

    /// `RequestExecutor`: the transport layer every package call routes
    /// through. `fetchLayer` is the default implementation; `middleware(fn)`
    /// wraps every request it sends.
    #[derive(Clone, Default)]
    pub struct RequestExecutor {
        pub middleware: Option<HttpMiddleware>,
    }

    impl std::fmt::Debug for RequestExecutor {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("RequestExecutor").field("has_middleware", &self.middleware.is_some()).finish()
        }
    }

    impl RequestExecutor {
        /// `RequestExecutor.middleware(fn)`: wrap every provider request.
        pub fn with_middleware(
            middleware: HttpMiddleware,
        ) -> RequestExecutor {
            RequestExecutor { middleware: Some(middleware) }
        }
    }
}

pub mod route_modality {
    /// `Endpoint`: a concrete protocol endpoint.
    #[derive(Debug, Clone, Default, PartialEq)]
    pub struct Endpoint {
        pub id: String,
        pub url: String,
    }
    pub type DecisionRoute = Endpoint;
    pub type EmbeddingRoute = Endpoint;
    pub type MediaRoute = Endpoint;
    pub type MediaProtocol = &'static str;
}

pub mod route_transport {
    /// `Framing`: how a stream is split into events (SSE, JSON lines, ...).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Framing {
        ServerSentEvents,
        JsonLines,
        SingleJson,
    }

    /// `Protocol`: a wire protocol identifier.
    pub type Protocol = &'static str;

    /// `HttpTransport`: request/response transport.
    #[derive(Debug, Clone, Default)]
    pub struct HttpTransport;

    /// `WebSocketTransport`: socket transport with channel drivers.
    #[derive(Debug, Clone, Default)]
    pub struct WebSocketTransport;

    /// The WebSocket channel type surface from `transport/index.ts`.
    #[derive(Debug, Clone, Default)]
    pub struct WebSocketChannelTypes {
        pub channel_checkpoint: Option<String>,
        pub channel_create: Option<String>,
        pub channel_observation: Option<String>,
        pub connection: Option<String>,
    }
}

pub mod route_shared {
    /// `ProviderShared` from `protocols/shared.ts`.
    #[derive(Debug, Clone, Default, PartialEq)]
    pub struct ProviderShared;

    /// `ProtocolID` / `RouteID` from the schema barrel.
    pub type ProtocolID = String;
    pub type RouteID = String;

    /// `mergeTransport`: combine transport options.
    pub fn mergeTransport(base: Option<&str>, override_: Option<&str>) -> Option<String> {
        override_.map(|s| s.to_string()).or_else(|| base.map(|s| s.to_string()))
    }

    /// `emptyInputJsonSchema` from `tool.ts`.
    pub use crate::tool::emptyInputJsonSchema;

    /// `ProviderPackage` from `provider-package.ts`.
    pub use crate::provider_package::{Definition as ProviderPackage, Model as ProviderModel};
}

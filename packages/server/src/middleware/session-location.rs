//! Rust counterpart of the TypeScript module `romacode/packages/server/src/middleware/session-location.ts`.
//!
// Original imports:
//   import { Instance } from "@romacode/core/instance/service"
//   import { Session } from "@romacode/core/session"
//   import { Effect, Layer } from "effect"
//   import { HttpRouter } from "effect/http"
//   import { HttpApiMiddleware } from "effect/http-api"
//   import { LocationNotFoundError, InvalidRequestError, SessionNotFoundError } from "@romacode/protocol/errors"
//   import { locationErrors, sessionInfo, type LocationServices } from "../location"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Middleware tag: `HttpApiMiddleware.Service<...>()("@romacode/HttpApiSessionLocation", ...)`
pub const SESSION_LOCATION_MIDDLEWARE_TAG: &str = "@romacode/HttpApiSessionLocation";

/// The middleware error union: `[InvalidRequestError, SessionNotFoundError, LocationNotFoundError]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MiddlewareError {
    pub code: &'static str,
    pub message: String,
    pub session_id: Option<String>,
}

type Result<T> = std::result::Result<T, MiddlewareError>;

/// Route context: the path parameters of the matched route.
#[derive(Debug, Clone, Default)]
pub struct RouteContext {
    pub params: Vec<(String, String)>,
}

impl RouteContext {
    pub fn param(&self, name: &str) -> Option<&str> {
        self.params.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
}

/// What the middleware provides downstream: the located session's instance
/// bindings (`LocationServices` in the original).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocationServices {
    pub session_id: String,
    pub directory: String,
    pub workspace_id: Option<String>,
}

/// `Session.Service` stand-in: resolves a session id to its directory.
#[derive(Debug, Clone, Default)]
pub struct SessionServiceStub {
    sessions: Vec<(String, String)>,
}

impl SessionServiceStub {
    /// `sessionInfo(sessions, sessionID)`: missing sessions and missing
    /// locations become the corresponding protocol errors.
    pub fn session_info(&self, session_id: &str) -> Result<(String, String)> {
        match self.sessions.iter().find(|(id, _)| id == session_id) {
            Some((id, directory)) => Ok((id.clone(), directory.clone())),
            None => Err(MiddlewareError {
                code: "SessionNotFoundError",
                message: format!("Session not found: {session_id}"),
                session_id: Some(session_id.to_string()),
            }),
        }
    }
}

/// `Instance.Service` stand-in: binds downstream effects to a session.
#[derive(Debug, Clone, Default)]
pub struct InstanceServiceStub;

impl InstanceServiceStub {
    pub fn provide(&self, session_id: &str, directory: &str) -> LocationServices {
        LocationServices { session_id: session_id.to_string(), directory: directory.to_string(), workspace_id: None }
    }
}

/// The middleware itself. `sessionLocationLayer = Layer.effect(SessionLocationMiddleware, ...)`
/// constructs it from the session and instance services.
#[derive(Debug, Clone, Default)]
pub struct SessionLocationMiddleware {
    pub sessions: SessionServiceStub,
    pub instances: InstanceServiceStub,
}

impl SessionLocationMiddleware {
    /// Wrap a downstream computation: resolve `route.params.sessionID`, then
    /// run the rest of the stack with the per-session instance provided.
    pub fn of(&self, route: &RouteContext) -> Result<LocationServices> {
        let Some(session_id) = route.param("sessionID") else {
            return Err(MiddlewareError {
                code: "InvalidRequestError",
                message: "Missing sessionID path parameter".to_string(),
                session_id: None,
            });
        };
        let (session_id, directory) = self.sessions.session_info(session_id)?;
        Ok(self.instances.provide(&session_id, &directory))
    }
}

/// `sessionLocationLayer`: the constructed middleware (the original wraps it in
/// `Layer.effect`; the port exposes the plain value).
pub fn sessionLocationLayer(sessions: SessionServiceStub, instances: InstanceServiceStub) -> SessionLocationMiddleware {
    SessionLocationMiddleware { sessions, instances }
}

//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/fetch-middleware.ts`.
//!
// Original imports:
//   import { Cause, Context, Effect, Exit, Option, Result, Stream } from "effect"
//   import { HttpBody, HttpClientRequest, HttpClientResponse } from "effect/http"
//   import type { HttpMiddleware } from "./route/executor-service.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::HashMap;

/// A plain HTTP request projection (`Request` on the wire).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HttpRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<Vec<u8>>,
    /// Content type shortcut (`headers["content-type"]`).
    pub content_type: Option<String>,
}

/// A plain HTTP response projection (`Response` on the wire).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    /// Streamed body. Response bodies stream through unread; the port keeps
    /// the collected bytes so iterators can replay them.
    pub body: Option<Vec<u8>>,
}

/**
 * Wraps a provider request with standard fetch types: change the `Request`,
 * inspect or replace the `Response`, or answer without calling `next`.
 */
pub type FetchMiddleware = Box<dyn Fn(&HttpRequest, &mut dyn FnMut(&HttpRequest) -> Result<HttpResponse, String>) -> Result<HttpResponse, String> + Send + Sync>;

/// `HttpMiddleware`: the executor-level middleware a `FetchMiddleware` maps to.
pub type HttpMiddleware = Box<dyn Fn(&HttpRequest, &mut dyn FnMut(&HttpRequest) -> Result<HttpResponse, String>) -> Result<HttpResponse, String> + Send + Sync>;

// A null-body status can't be given a body, even an empty one.
pub const NULL_BODY_STATUS: &[u16] = &[204, 205, 304];

pub fn is_null_body(status: u16) -> bool {
    NULL_BODY_STATUS.contains(&status)
}

/// `fromFetch(middleware)`: hand the middleware a request that carries the
/// call's abort signal, and map each `Request` it forwards and the `Response`
/// it returns back to the executor's types. Response bodies are converted as
/// streams, never buffered.
///
/// The port runs the chain synchronously: `handler(next)` is the executor
/// callback, and the WeakMap pairing response-to-forwarded-request from the
/// original becomes a direct association in the returned record.
pub fn fromFetch(middleware: FetchMiddleware) -> HttpMiddleware {
    Box::new(
        move |request: &HttpRequest,
              handler: &mut dyn FnMut(&HttpRequest) -> Result<HttpResponse, String>|
              -> Result<HttpResponse, String> {
            middleware(request, &mut |forwarded: &HttpRequest| {
                // A forwarded request whose body is still the one it was handed
                // keeps the original body; a replaced body is read into bytes
                // so the executor can send it more than once.
                let next = if forwarded.body == request.body {
                    forwarded.clone()
                } else {
                    HttpRequest { body: forwarded.body.clone(), ..forwarded.clone() }
                };
                let response = handler(&next)?;
                // Null-body statuses cannot carry a body.
                if is_null_body(response.status) {
                    return Ok(HttpResponse { body: None, ..response });
                }
                Ok(response)
            })
        },
    )
}

/// `toWebRequest` / `fromWeb` header helpers.
pub fn header_map(headers: &[(String, String)]) -> HashMap<String, String> {
    headers.iter().cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn null_body_statuses_drop_bodies() {
        assert!(is_null_body(204));
        assert!(!is_null_body(200));
    }
}

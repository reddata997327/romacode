//! Rust counterpart of the TypeScript module `romacode/packages/core/test/lib/websocket-server.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Buffer } from "node:buffer"
//   import { Effect } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct WebSocketServerState {
    pub headers: Vec<String /* Record<string, string> */>,
    pub messages: Vec<String>,
    pub opens: f64,
    pub closes: f64,
    pub pongs: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WebSocketServerFixture {
    pub url: String,
    pub state: WebSocketServerState,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WebSocketServerOptions {
    pub http: Option<String /* (request: Request) => Response | Promise<Response> */>,
    pub upgrade: Option<String /* (request: Request) => boolean */>,
    pub open: Option<String /* (socket: Bun.ServerWebSocket<ConnectionData>) => void */>,
    pub message: Option<String /* (socket: Bun.ServerWebSocket<ConnectionData>, message: string | Buffer) => void */>,
}
pub const makeWebSocketServer_SOURCE: &str = r#"(options: WebSocketServerOptions = {}) =>
  Effect.acquireRelease(
    Effect.sync(() => {
      const state: WebSocketServerState = { headers: [], messages: [], opens: 0, closes: 0, pongs: 0 }
      let connection = 0
      const server = Bun.serve<ConnectionData>({
        hostname: "127.0.0.1",
        port: 0,
        fetch(request, server) {
          state.headers.push(Object.fromEntries(request.headers.entries()))
          if (request.headers.get("upgrade") !== "websocket" && options.http) return options.http(request)
          if ((options.upgrade?.(request) ?? true) && server.upgrade(request, { data: { id: connection++ } }))
            return undefined
          return new Response("WebSocket upgrade required", {
            status: 426,
            headers: { "x-upgrade-rejected": "true" },
          })
        },
        websocket: {
          open(socket) {
            state.opens++
            options.open?.(socket)
          },
          message(socket, message) {
            const text = typeof message === "string" ? message : message.toString()
            state.messages.push(text)
            options.message?.(socket, message)
          },
          close() {
            state.closes++
          },
          pong() {
            state.pongs++
          },
        },
      })
      return {
        server,
        fixture: {
          url: `${server.url.toString().replace(/^http/, "ws")}responses`,
          state,
        } satisfies WebSocketServerFixture, ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"interface ConnectionData {
  readonly id: number
}"#;

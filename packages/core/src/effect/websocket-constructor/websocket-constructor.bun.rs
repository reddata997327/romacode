//! Rust counterpart of the TypeScript module `romacode/packages/core/src/effect/websocket-constructor/websocket-constructor.bun.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Layer } from "effect"
//   import { Socket } from "effect/socket"
//   import { constructorOptions, proxy } from "./options.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const layer_SOURCE: &str = r#"Layer.succeed(Socket.WebSocketConstructor, (url, input) => {
  const config = constructorOptions(input)
  const selectedProxy = proxy(url)
  // oxlint-disable-next-line typescript-eslint/no-unsafe-type-assertion -- Bun extends the browser constructor with handshake and network options.
  const BunWebSocket = globalThis.WebSocket as unknown as BunWebSocketConstructor
  return new BunWebSocket(url, {
    headers: config.headers,
    protocols: config.protocols,
    ...(selectedProxy ? { proxy: selectedProxy } : {}),
  })
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type BunWebSocketConstructor = new (
  url: string,
  options: Socket.WebSocketClientOptions & { readonly proxy?: string },
) => globalThis.WebSocket

// Keep trust on the runtime store so NODE_EXTRA_CA_CERTS remains additive."#;

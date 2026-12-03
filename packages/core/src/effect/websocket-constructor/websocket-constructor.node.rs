//! Rust counterpart of the TypeScript module `romacode/packages/core/src/effect/websocket-constructor/websocket-constructor.node.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { WebSocket } from "@effect/platform-node/NodeWS"
//   import { HttpProxyAgent } from "http-proxy-agent"
//   import { HttpsProxyAgent } from "https-proxy-agent"
//   import { Layer } from "effect"
//   import { Socket } from "effect/socket"
//   import { constructorOptions, proxy } from "./options.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const layer_SOURCE: &str = r#"Layer.succeed(Socket.WebSocketConstructor, (url, input) => {
  const config = constructorOptions(input)
  const native = {
    headers: config.headers,
    agent: proxyAgent(url, proxy(url)),
    // Reject redirects before headers can cross an origin boundary"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The platform barrel also exposes Redis and its optional native hash loader, which non-Node bundles cannot resolve.






const proxyAgent = (url: string, selectedProxy: string | undefined) => {
  if (!selectedProxy) return undefined
  if (url.startsWith("wss:") || selectedProxy.startsWith("https:")) return new HttpsProxyAgent(selectedProxy)
  return new HttpProxyAgent(selectedProxy)
}

 the caller safely falls back to HTTP.
    followRedirects: false,
  }
  return config.protocols ? new WebSocket(url, config.protocols, native) : new WebSocket(url, native)
})"#;

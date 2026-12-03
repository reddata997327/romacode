//! Rust counterpart of the TypeScript module `romacode/packages/plugin-browser/src/proxy.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { randomBytes, timingSafeEqual } from "node:crypto"
//   import {
//   import { Duplex } from "node:stream"
//   import { Schema } from "effect"
//   import { BrowserProxyMachine } from "./proxy-machine.js"
//   import { Browser } from "./rpc.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Transport = String; // original interface had only unsupported members
pub type StreamTransport = String; // original interface had only unsupported members
pub type ProxyTransport = String /* Transport | StreamTransport */; // original: type ProxyTransport = Transport | StreamTransport
pub type Proxy = String /* Awaited<ReturnType<typeof make>> */; // original: type Proxy = Awaited<ReturnType<typeof make>>
// Original TypeScript signature (async in the original).
pub fn make(_transport: ProxyTransport) {
    // const username = randomBytes(16).toString("hex")
    //   const password = randomBytes(32).toString("hex")
    //   const expected = Buffer.from(`Basic ${Buffer.from(`${username}:${password}`).toString("base64")}`)
    //   const clients = new Set<Duplex>()
    //   const tunnels = new Set<Duplex>()
    //   const pending = new Set<AbortController>()
    //   const originPools = new Map<string, Agent>()
    //   const closed = Promise.withResolvers<void>()
    //   let state = BrowserProxyMachine.initial
    //
    //   const authorized = (value: string | undefined) => {
    //     if (!value) return false
    //     const actual = Buffer.from(value)
    //     return actual.length === expected.length && timingSafeEqual(actual, expected)
    //   }
    //
    //   const connect = async (destination: Browser.TunnelTarget, signal: AbortSignal) => {
    //     if (!BrowserProxyMachine.admits(state)) throw new Error("Browser proxy is closed")
    //     const abort = new AbortController()
    //     const cancel = () => abort.abort()
    //     signal.addEventListener("abort", cancel, { once: true })
    //     if (signal.aborted) cancel()
    //     pending.add(abort)
    //     try {
    //       const socket = isStreamTransport(transport)
    //         ? await transport.openStream(destination, abort.signal)
    //         : new TunnelSocket(transport, await transport.open(destination, abort.signal))
    //       if (!BrowserProxyMachine.admits(state) || abort.signal.aborted) {
    //         socket.destroy()
    //         throw new Error("Browser proxy connection was cancelled")
    //       }
    //       tunnels.add(socket)
    //       socket.once("close", () => tunnels.delete(socket))
    //       return socket
    //     } finally {
    //       pending.delete(abort)
    //       signal.removeEventListener("abort", cancel)
    //     }
    //   }
    //
    //   const clearPools = () => {
    //     for (const agent of originPools.values()) agent.destroy()
    //     originPools.clear()
    //   }
    //
    //   const offReset = isStreamTransport(transport) ? transport.onReset?.(clearPools) : undefined
    //
    //   /**
    //    * Returns a per-origin HTTP/1.1 keep-alive Agent scoped strictly to this attachment's proxy.
    //    * Each origin key is canonicalized `host:port`
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Legacy chunked RPC transport. */
/** Streaming duplex transport backed by the prewarmed binary WebSocket multiplexer. */
const MAX_POOLED_ORIGINS = 64
const MAX_SOCKETS_PER_ORIGIN = 8
const MAX_FREE_SOCKETS_PER_ORIGIN = 6
const IDLE_POOL_SOCKET_TIMEOUT_MS = 30_000

function isStreamTransport(transport: ProxyTransport): transport is StreamTransport {
  return "openStream" in transport
}

// Desktop-only leaf. This listener is never loaded by the server plugin.
 sockets are never shared across origins or attachments.
   */
  const agentForOrigin = (destination: Browser.TunnelTarget) => {
    const key = `${destination.host.toLowerCase()}:${destination.port}`
    const existing = originPools.get(key)
    if (existing) {
      // Refresh LRU order.
      originPools.delete(key)
      originPools.set(key, existing)
      return existing
    }
    if (originPools.size >= MAX_POOLED_ORIGINS) {
      const oldest = originPools.keys().next().value
      if (oldest !== undefined) {
        originPools.get(oldest)?.destroy()
        originPools.delete(oldest)
      }
    }
    const agent = new Agent({
      keepAlive: true,
      keepAliveMsecs: 15_000,
      maxSockets: MAX_SOCKETS_PER_ORIGIN,
      maxFreeSockets: MAX_FREE_SOCKETS_PER_ORIGIN,
      timeout: IDLE_POOL_SOCKET_TIMEOUT_MS,
      scheduling: "lifo",
    })
    // Intercept async socket creation so each pooled socket dials through the attachment's tunnel.
    const createConnection = (
      _options: unknown,
      callback?: (error: Error | null, socket?: Duplex) => void,
    ) => {
      const abort = new AbortController()
      if (!callback) throw new Error("Browser proxy pool requires async createConnection callback")
      void connect(destination, abort.signal).then(
        (socket) => {
          // Keep an error sink on pooled sockets so an async nextTick error after `agent.destroy()`
          // removes http.Agent's own listener cannot surface as an uncaught exception; active
          // ClientRequests still receive the same error via their own socket error listener.
          socket.on("error", () => {
            if (!socket.destroyed) socket.destroy()
          })
          // Half-open sockets whose upstream server closes them while idle must leave the pool immediately.
          socket.once("end", () => {
            if (!socket.destroyed) socket.destroy()
          })
          callback(null, socket)
        },
        (error: unknown) => callback(asError(error)),
      )
      return undefined as unknown as Duplex
    }
    // SAFETY: Node's http.Agent invokes `createConnection(options, callback)` when a callback is accepted.
    // oxlint-disable-next-line typescript-eslint/no-unsafe-type-assertion
    agent.createConnection = createConnection as unknown as typeof agent.createConnection
    originPools.set(key, agent)
    return agent
  }

  const server = createServer({ maxHeaderSize: 64 * 1024 }, (incoming, response) => {
    void forward(incoming, response, agentForOrigin, authorized).catch((error: unknown) => {
      if (!response.headersSent) {
        const body = error instanceof Error ? error.message.slice(0, 256) : "Bad Gateway"
        response.writeHead(502, {
          connection: "close",
          "content-type": "text/plain; charset=utf-8",
          "content-length": String(Buffer.byteLength(body)),
        })
        response.end(body)
        return
      }
      response.destroy()
    })
  })
  server.requestTimeout = 30_000
  server.headersTimeout = 10_000
  server.keepAliveTimeout = 30_000
  server.on("connection", (socket) => {
    // A backlog connection can surface while the server drains after `close()`.
    if (!BrowserProxyMachine.admits(state)) {
      socket.destroy()
      return
    }
    clients.add(socket)
    socket.setNoDelay(true)
    socket.on("error", () => socket.destroy())
    socket.once("close", () => clients.delete(socket))
  })
  const upgrade = (incoming: IncomingMessage, socket: Duplex, head: Buffer, connectMethod: boolean) => {
    // Setup can throw before the close listeners pair the tunnel with the client socket.
    let opened: Duplex | undefined
    void (async () => {
      if (!authorized(incoming.headers["proxy-authorization"])) {
        socket.end(
          'HTTP/1.1 407 Proxy Authentication Required\r\nProxy-Authenticate: Basic realm="Romacode Browser Proxy"\r\nContent-Length: 0\r\nConnection: close\r\n\r\n',
        )
        return
      }
      const url = parseURL(connectMethod ? `https://${incoming.url ?? ""}` : incoming.url)
      if (!url || (!connectMethod && incoming.headers.upgrade?.toLowerCase() !== "websocket")) {
        socket.end("HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
        return
      }
      const abort = new AbortController()
      const cancel = () => abort.abort()
      socket.once("close", cancel)
      socket.pause()
      try {
        const tunnel = await connect(target(url), abort.signal)
        opened = tunnel
        if (socket.destroyed) {
          tunnel.destroy()
          return
        }
        if (connectMethod) socket.write("HTTP/1.1 200 Connection Established\r\n\r\n")
        if (!connectMethod) {
          const headers = forwardedHeaders(incoming.headers)
          headers.host = url.host
          headers.connection = "Upgrade"
          headers.upgrade = "websocket"
          tunnel.write(
            `${incoming.method} ${url.pathname}${url.search} HTTP/1.1\r\n${Object.entries(headers)
              .flatMap(([key, value]) =>
                value === undefined
                  ? []
                  : (Array.isArray(value) ? value : [value]).map((item) => `${key}: ${item}\r\n`),
              )
              .join("")}\r\n`,
          )
        }
        if (head.byteLength) tunnel.write(head)
        // Attach explicit error handlers before `pipe()` so Node's pipe error handler never rethrows on teardown.
        socket.on("error", () => tunnel.destroy())
        "#;

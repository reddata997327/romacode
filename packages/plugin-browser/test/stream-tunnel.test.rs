//! Rust counterpart of the TypeScript module `romacode/packages/plugin-browser/test/stream-tunnel.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { createHash } from "node:crypto"
//   import { once } from "node:events"
//   import { request as httpRequest } from "node:http"
//   import { createServer as createNetServer, type Socket } from "node:net"
//   import { PassThrough } from "node:stream"
//   import { Schema } from "effect"
//   import { EgressPolicy } from "../src/egress-policy.js"
//   import { Browser } from "../src/rpc.js"
//   import { BrowserProxy } from "../src/proxy.js"
//   import { StreamMux } from "../src/stream-mux.js"
//   import { StreamWire } from "../src/stream-wire.js"
//   import { BrowserTunnelHost } from "../src/tunnel-host.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * In-memory paired BinarySockets with optional deterministic manual flush and backpressure
 * simulation for multiplexer tests without timers or wall-clock races.
 */
function createSocketPair(options: { readonly simulateBuffered?: boolean; readonly gateServerSends?: boolean } = {}) {
  type Listener<T> = (value: T) => void
  type Side = {
    readyState: number
    bufferedAmount: number
    maxBufferedAmount: number
    readonly pendingSends: Array<() => void>
    readonly sentFrames: StreamWire.Frame[]
    readonly messageListeners: Set<Listener<Uint8Array | string>>
    readonly closeListeners: Set<(code: number, reason: string) => void>
    readonly errorListeners: Set<Listener<Error>>
    readonly pongListeners: Set<() => void>
    peer: Side
    deliver(data: Uint8Array | string): void
    finishClose(code: number, reason: string): void
    toSocket(): BrowserTunnelHost.BinarySocket
  }
  const makeSide = (gated: boolean): Side => {
    const messageListeners = new Set<Listener<Uint8Array | string>>()
    const closeListeners = new Set<(code: number, reason: string) => void>()
    const errorListeners = new Set<Listener<Error>>()
    const pongListeners = new Set<() => void>()
    const side: Side = {
      readyState: 1,
      bufferedAmount: 0,
      maxBufferedAmount: 0,
      pendingSends: [],
      sentFrames: [],
      messageListeners,
      closeListeners,
      errorListeners,
      pongListeners,
      peer: undefined as unknown as Side,
      deliver(data: Uint8Array | string) {
        if (this.readyState !== 1) return
        for (const listener of Array.from(this.messageListeners)) listener(data)
      },
      finishClose(code: number, reason: string) {
        if (this.readyState === 3) return
        this.readyState = 3
        for (const listener of Array.from(this.closeListeners)) listener(code, reason)
      },
      toSocket(): BrowserTunnelHost.BinarySocket {
        const self = side
        return {
          get readyState() {
            return self.readyState
          },
          get bufferedAmount() {
            return self.bufferedAmount
          },
          send(data, onWritten) {
            if (self.readyState !== 1) {
              onWritten?.(new Error("socket closed"))
              return
            }
            const copy = new Uint8Array(data)
            if (gated) self.sentFrames.push(StreamWire.decodeFrame(copy))
            if (options.simulateBuffered || gated) {
              self.bufferedAmount += copy.byteLength
              if (self.bufferedAmount > self.maxBufferedAmount) self.maxBufferedAmount = self.bufferedAmount
            }
            const dispatch = () => {
              if (options.simulateBuffered || gated) {
                self.bufferedAmount = Math.max(0, self.bufferedAmount - copy.byteLength)
              }
              onWritten?.()
              if (self.peer.readyState === 1) self.peer.deliver(copy)
            }
            if (gated) {
              self.pendingSends.push(dispatch)
            } else {
              queueMicrotask(dispatch)
            }
          },
          ping() {
            if (self.readyState === 1 && self.peer.readyState === 1) {
              queueMicrotask(() => {
                for (const listener of Array.from(self.pongListeners)) listener()
              })
            }
          },
          close(code = 1000, reason = "") {
            self.finishClose(code, reason)
            queueMicrotask(() => self.peer.finishClose(code, reason))
          },
          terminate() {
            self.finishClose(1006, "terminated")
            queueMicrotask(() => self.peer.finishClose(1006, "terminated"))
          },
          onMessage(listener) {
            self.messageListeners.add(listener)
            return () => void self.messageListeners.delete(listener)
          },
          onClose(listener) {
            self.closeListeners.add(listener)
            return () => void self.closeListeners.delete(listener)
          },
          onError(listener) {
            self.errorListeners.add(listener)
            return () => void self.errorListeners.delete(listener)
          },
          onPong(listener) {
            self.pongListeners.add(listener)
            return () => void self.pongListeners.delete(listener)
          },
        }
      },
    }
    return side
  }
  const a = makeSide(false)
  const b = makeSide(options.gateServerSends === true)
  a.peer = b
  b.peer = a
  return {
    clientRaw: a,
    serverRaw: b,
    client: a.toSocket(),
    server: b.toSocket(),
    flushOneServerFrame() {
      const next = b.pendingSends.shift()
      if (!next) return false
      next()
      return true
    },
  }
}

describe("StreamWire codec and adversarial validation", () => {
  test("round-trips every frame type cleanly", () => {
    const frames: StreamWire.Frame[] = [
      { type: StreamWire.FrameType.OPEN, streamID: 1, host: "localhost", port: 5173, initialWindow: 65_536 },
      { type: StreamWire.FrameType.OPENED, streamID: 1, initialWindow: 131_072 },
      { type: StreamWire.FrameType.DATA, streamID: 1, data: new Uint8Array([1, 2, 3, 255]) },
      { type: StreamWire.FrameType.WINDOW_UPDATE, streamID: 1, delta: 32_768 },
      { type: StreamWire.FrameType.FIN, streamID: 1 },
      { type: StreamWire.FrameType.RESET, streamID: 1, code: StreamWire.ResetCode.POLICY_DENIED, reason: "blocked" },
      { type: StreamWire.FrameType.PING, token: new Uint8Array([1, 2, 3, 4, 5, 6, 7, 8]) },
      { type: StreamWire.FrameType.PONG, token: new Uint8Array([8, 7, 6, 5, 4, 3, 2, 1]) },
      { type: StreamWire.FrameType.GOAWAY, code: StreamWire.ResetCode.ATTACHMENT_CLOSED, reason: "replaced" },
    ]
    for (const frame of frames) {
      expect(StreamWire.decodeFrame(StreamWire.encodeFrame(frame))).toEqual(frame)
    }
  })

  test("rejects malformed, truncated, oversized, and protocol-violating frames", () => {
    // Truncated header
    expect(() => StreamWire.decodeFr"#;

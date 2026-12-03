//! Rust counterpart of the TypeScript module `romacode/packages/plugin-browser/src/stream-mux.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { randomBytes } from "node:crypto"
//   import type { Socket } from "node:net"
//   import { Duplex } from "node:stream"
//   import { EgressPolicy } from "./egress-policy.js"
//   import type { Browser } from "./rpc.js"
//   import { StreamWire } from "./stream-wire.js"
//   import { BrowserTunnelHost } from "./tunnel-host.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MuxOptions {
    pub streamWindowBytes: Option<f64>,
    pub creditBatchBytes: Option<f64>,
    pub frameChunkBytes: Option<f64>,
    pub maxWsBufferedBytes: Option<f64>,
    pub maxStreams: Option<f64>,
    pub maxPendingConnects: Option<f64>,
    pub maxAttachmentBufferedBytes: Option<f64>,
    pub streamOutboundHighWaterBytes: Option<f64>,
    pub heartbeatIntervalMs: Option<f64>,
    pub heartbeatTimeoutMs: Option<f64>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ServerMuxOptions {
    pub connectTimeoutMs: Option<f64>,
    pub connect: Option<String /* ( */>,
    pub target: String /* Browser.TunnelTarget, */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MuxCloseInfo {
    pub code: f64,
    pub reason: String,
    pub replaced: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ServerMux {
    pub closed: MuxCloseInfo,
    pub activeStreams: String /* () => number */,
    pub bufferedBytes: String /* () => number */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClientMux {
    pub closed: MuxCloseInfo,
    pub activeStreams: String /* () => number */,
    pub bufferedBytes: String /* () => number */,
    pub isClosed: String /* () => boolean */,
}
// Original TypeScript signature (returns ServerMux).
pub fn createServerMux(_socket: String /* BrowserTunnelHost.BinarySocket */, _options: ServerMuxOptions) {
    // const cfg = resolveConfig(options)
    //   const connectTarget = options.connect ?? EgressPolicy.resolveAndConnect
    //   const closedDeferred = Promise.withResolvers<MuxCloseInfo>()
    //   let closed = false
    //   let attachmentBytes = 0
    //   let pendingConnects = 0
    //
    //   type ServerStream = WritableStream & {
    //     readonly id: number
    //     status: "connecting" | "open" | "closed"
    //     readonly connectAbort: AbortController
    //     target?: Socket
    //     sendWindow: number
    //     recvWindow: number
    //     consumedSinceCredit: number
    //     inboundPendingBytes: number
    //     readonly outboundChunks: Uint8Array[]
    //     outboundOffset: number
    //     outboundBytes: number
    //     outboundFinPending: boolean
    //     outboundFinSent: boolean
    //     inboundFinReceived: boolean
    //     paused: boolean
    //   }
    //
    //   const streams = new Map<number, ServerStream>()
    //
    //   const reserveBytes = (bytes: number) => {
    //     if (bytes <= 0) return true
    //     if (attachmentBytes + bytes > cfg.maxAttachmentBufferedBytes) return false
    //     if (!cfg.globalLimits.tryReserveBytes(bytes)) return false
    //     attachmentBytes += bytes
    //     return true
    //   }
    //
    //   const releaseBytes = (bytes: number) => {
    //     if (bytes <= 0) return
    //     attachmentBytes = Math.max(0, attachmentBytes - bytes)
    //     cfg.globalLimits.releaseBytes(bytes)
    //   }
    //
    //   const writer = createFrameWriter(socket, cfg.maxWsBufferedBytes, () => {
    //     shutdown(1006, "write failed", false)
    //   })
    //
    //   const heartbeat = startHeartbeat(socket, writer, cfg.heartbeatIntervalMs, cfg.heartbeatTimeoutMs, () => {
    //     shutdown(1001, "heartbeat timeout", true)
    //   })
    //
    //   const cleanupStream = (stream: ServerStream, sendReset?: { readonly code: StreamWire.ResetCodeValue; readonly reason: string }) => {
    //     if (stream.status === "closed") return
    //     const wasConnecting = stream.status === "connecting"
    //     stream.status = "closed"
    //     streams.delete(stream.id)
    //     cfg.globalLimits.releaseStream()
    //     if (wasConnecting) {
    //       pendingConnects = Math.max(0, pendingConnects - 1)
    //       cfg.globalLimits.releasePendingConnect()
    //       stream.connectAbort.abort()
    //     }
    // // ... (truncated 370 lines)
}
// Original TypeScript signature (returns ClientMux).
pub fn createClientMux(_socket: String /* BrowserTunnelHost.BinarySocket */, _options: String /* MuxOptions = {} */) {
    // const cfg = resolveConfig({
    //     streamWindowBytes: StreamWire.DEFAULT_CLIENT_STREAM_WINDOW_BYTES,
    //     ...options,
    //   })
    //   const closedDeferred = Promise.withResolvers<MuxCloseInfo>()
    //   let closed = false
    //   let closeReason = "Browser tunnel disconnected."
    //   let nextStreamID = 1
    //   let attachmentBytes = 0
    //   let pendingConnects = 0
    //
    //   type ClientStream = WritableStream & {
    //     readonly id: number
    //     status: "opening" | "open" | "closed"
    //     readonly opened: ReturnType<typeof Promise.withResolvers<Duplex>>
    //     duplex?: StreamDuplex
    //     sendWindow: number
    //     recvWindow: number
    //     consumedSinceCredit: number
    //     readonly inboundChunks: Uint8Array[]
    //     inboundBytes: number
    //     inboundFinReceived: boolean
    //     readonly outboundChunks: Uint8Array[]
    //     outboundOffset: number
    //     outboundBytes: number
    //     outboundFinPending: boolean
    //     outboundFinSent: boolean
    //     writeResume?: (error?: Error | null) => void
    //     finalCallback?: (error?: Error | null) => void
    //   }
    //
    //   const streams = new Map<number, ClientStream>()
    //
    //   const reserveBytes = (bytes: number) => {
    //     if (bytes <= 0) return true
    //     if (attachmentBytes + bytes > cfg.maxAttachmentBufferedBytes) return false
    //     attachmentBytes += bytes
    //     return true
    //   }
    //
    //   const releaseBytes = (bytes: number) => {
    //     if (bytes <= 0) return
    //     attachmentBytes = Math.max(0, attachmentBytes - bytes)
    //   }
    //
    //   const writer = createFrameWriter(socket, cfg.maxWsBufferedBytes, (error) => {
    //     shutdown(1006, error.message, true)
    //   })
    //
    //   const heartbeat = startHeartbeat(socket, writer, cfg.heartbeatIntervalMs, cfg.heartbeatTimeoutMs, () => {
    //     shutdown(1001, "Browser tunnel heartbeat timed out.", true)
    //   })
    //
    //   const cleanupStream = (
    //     stream: ClientStream,
    //     input: {
    //       readonly error?: Error
    //       readonly normalClose?: boolean
    //       readonly sendReset?: StreamWire.ResetCodeValue
    //       readonly resetReason?: string
    // // ... (truncated 459 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"interface WritableStream {
  inRoundRobin: boolean
  hasWritableOutput(): boolean
  nextOutboundFrame(): Uint8Array | undefined
}

const WS_OPEN = 1
const MAX_INFLIGHT_WS_SENDS = 16
const DRAIN_RETRY_MS = 4

function resolveConfig(options: MuxOptions) {
  const streamWindowBytes = clamp(
    options.streamWindowBytes ?? StreamWire.DEFAULT_STREAM_WINDOW_BYTES,
    4096,
    StreamWire.MAX_STREAM_WINDOW_BYTES,
  )
  const creditBatchBytes = Math.max(
    1,
    Math.min(options.creditBatchBytes ?? Math.min(256 * 1024, Math.floor(streamWindowBytes / 4)), streamWindowBytes),
  )
  const frameChunkBytes = clamp(
    options.frameChunkBytes ?? StreamWire.FRAME_DATA_CHUNK_BYTES,
    1024,
    StreamWire.MAX_FRAME_PAYLOAD_BYTES,
  )
  const maxWsBufferedBytes = Math.max(frameChunkBytes, options.maxWsBufferedBytes ?? StreamWire.MAX_WS_BUFFERED_BYTES)
  const maxStreams = Math.max(1, options.maxStreams ?? StreamWire.MAX_STREAMS_PER_ATTACHMENT)
  const maxPendingConnects = Math.max(1, options.maxPendingConnects ?? StreamWire.MAX_PENDING_CONNECTS_PER_ATTACHMENT)
  const maxAttachmentBufferedBytes = Math.max(
    streamWindowBytes,
    options.maxAttachmentBufferedBytes ?? StreamWire.MAX_ATTACHMENT_BUFFERED_BYTES,
  )
  const streamOutboundHighWaterBytes = Math.max(
    frameChunkBytes,
    options.streamOutboundHighWaterBytes ?? Math.min(256 * 1024, streamWindowBytes),
  )
  const streamOutboundLowWaterBytes = Math.max(frameChunkBytes, Math.floor(streamOutboundHighWaterBytes / 2))
  const heartbeatIntervalMs = options.heartbeatIntervalMs ?? 25_000
  const heartbeatTimeoutMs = options.heartbeatTimeoutMs ?? 60_000
  const globalLimits = options.globalLimits ?? BrowserTunnelHost.defaultGlobalLimits

  return {
    streamWindowBytes,
    creditBatchBytes,
    frameChunkBytes,
    maxWsBufferedBytes,
    maxStreams,
    maxPendingConnects,
    maxAttachmentBufferedBytes,
    streamOutboundHighWaterBytes,
    streamOutboundLowWaterBytes,
    heartbeatIntervalMs,
    heartbeatTimeoutMs,
    globalLimits,
  }
}

/**
 * Single-writer frame scheduler:
 * - Always drains priority control frames first (OPEN, OPENED, WINDOW_UPDATE, RESET, PING, PONG, GOAWAY).
 * - Serves writable streams strictly round-robin, one bounded DATA frame per turn.
 * - Never pushes DATA frames once `socket.bufferedAmount >= maxWsBufferedBytes`, preventing a bulk
 *   download from burying interactive HMR/control traffic inside the WebSocket library or TCP send buffer.
 */
function createFrameWriter(
  socket: BrowserTunnelHost.BinarySocket,
  maxWsBufferedBytes: number,
  onWriteError: (error: Error) => void,
) {
  const controlQueue: Uint8Array[] = []
  const roundRobin: WritableStream[] = []
  let closed = false
  let inFlightSends = 0
  let pumping = false
  let drainTimer: ReturnType<typeof setTimeout> | undefined

  const scheduleDrainCheck = () => {
    if (closed || drainTimer) return
    drainTimer = setTimeout(() => {
      drainTimer = undefined
      pump()
    }, DRAIN_RETRY_MS)
    drainTimer.unref?.()
  }

  const pump = () => {
    if (closed || pumping || socket.readyState !== WS_OPEN) return
    pumping = true
    try {
      while (!closed && socket.readyState === WS_OPEN && inFlightSends < MAX_INFLIGHT_WS_SENDS) {
        const buffered = socket.bufferedAmount
        // Priority control frames (WINDOW_UPDATE, RESET, PING/PONG) may still transmit up to 2x cap
        // so neither side can deadlock waiting for credits while DATA is paused.
        if (controlQueue.length > 0 && (inFlightSends === 0 || buffered < maxWsBufferedBytes * 2)) {
          const frame = controlQueue.shift()!
          sendOne(frame)
          continue
        }
        if (buffered >= maxWsBufferedBytes) {
          scheduleDrainCheck()
          break
        }
        if (roundRobin.length === 0) break
        const stream = roundRobin.shift()!
        stream.inRoundRobin = false
        const frame = stream.nextOutboundFrame()
        if (stream.hasWritableOutput() && !stream.inRoundRobin) {
          stream.inRoundRobin = true
          roundRobin.push(stream)
        }
        if (frame) sendOne(frame)
      }
    } finally {
      pumping = false
    }
  }

  const sendOne = (frame: Uint8Array) => {
    inFlightSends += 1
    try {
      socket.send(frame, (error) => {
        inFlightSends = Math.max(0, inFlightSends - 1)
        if (error && !closed) {
          onWriteError(error)
          return
        }
        pump()
      })
    } catch (error) {
      inFlightSends = Math.max(0, inFlightSends - 1)
      onWriteError(asError(error))
    }
  }

  return {
    enqueueControl(frame: StreamWire.Frame) {
      if (closed) return
      controlQueue.push(StreamWire.encodeFrame(frame))
      pump()
    },
    markWritable(stream: WritableStream) {
      if (closed || stream.inRoundRobin || !stream.hasWritableOutput()) return
      stream.inRoundRobin = true
      roundRobin.push(stream)
      pump()
    },
    kick() {
      pump()
    },
    close() {
      closed = true
      controlQueue.length = 0
      roundRobin.length = 0
      if (drainTimer) {
        clearTimeout(drainTimer)
        drainTimer = undefined
      }
    },
  }
}

function startHeartbeat(
  socket: BrowserTunnelHost.BinarySocket,
  writer: ReturnType<typeof createFrameWriter>,
  intervalMs: number,
  timeoutMs: number,
  onTimeout: () => void,
) {
  let lastHeard = Date.now()
  const heard = () => {
    lastHeard = Date.now()
  }
  const offPong = socket.onPong?.(heard)
  let timer: ReturnType<typeof setInterval> | undefined
  if (intervalMs > 0) {
    timer = setInterval(() => {
      if (Date.now() - lastHeard > timeoutMs) {
        onTimeout()
        return
      }
      if (socket.readyState !== WS_OPEN) return
      socket.ping?.()
      writer.enqueueControl({ type: StreamWire.FrameType.PING, token: randomBytes(8) })
    }, intervalMs)
    timer.unref?.()
  }
  return {
    heard,
    stop() {
      if (timer) {
        clearInterval(timer)
        timer"#;

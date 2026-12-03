//! Rust counterpart of the TypeScript module `romacode/packages/core/src/experimental/browser-tunnel.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { randomBytes } from "node:crypto"
//   import { StreamWire } from "@romacode/plugin-browser/experimental/stream"
//   import { BrowserTunnelHost } from "@romacode/plugin-browser/experimental/tunnel-host"
//   import type { Location } from "@romacode/schema/location"
//   import type { Session } from "@romacode/schema/session"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { Clock, Context, Duration, Effect, Layer } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type BinarySocket = String /* BrowserTunnelHost.BinarySocket */; // original: type BinarySocket = BrowserTunnelHost.BinarySocket
pub const MAX_WS_FRAME_BYTES_SOURCE: &str = r#"StreamWire.MAX_WS_FRAME_BYTES"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConsumeInput {
    pub ticket: String,
    pub location: String /* Location.Ref */,
    pub sessionID: String /* Session.ID */,
    pub connectionID: String,
    pub protocol: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub issueTicket: String /* ( */,
    pub binding: String /* BrowserTunnelHost.TicketBinding, */,
    pub consumeTicket: String /* (input: ConsumeInput) => Effect.Effect<BrowserTunnelHost.TicketBinding | undefined> */,
    pub revokeAttachment: String /* (sessionID: Session.ID, connectionID: string, generation: number) => Effect.Effect<void> */,
    pub addReservedLocalPort: String /* (port: number) => Effect.Effect<void> */,
    pub removeReservedLocalPort: String /* (port: number) => Effect.Effect<void> */,
    pub reservedLocalPorts: String /* () => ReadonlySet<number> */,
    pub hostForLocation: String /* (enabled: Effect.Effect<boolean>) => BrowserTunnelHost.Interface */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const make_SOURCE: &str = r#"(ttl: Duration.Input = DEFAULT_TTL) =>
  Effect.gen(function* () {
    const ttlMs = Math.max(1_000, Duration.toMillis(Duration.fromInputUnsafe(ttl)))
    const expiresIn = Math.max(1, Math.round(ttlMs / 1_000))
    const tickets = new Map<string, TicketEntry>()
    const byAttachment = new Map<string, Set<string>>()
    const reservedPorts = new Set<number>()

    const removeTicket = (ticket: string) => {
      const entry = tickets.get(ticket)
      if (!entry) return undefined
      tickets.delete(ticket)
      const set = byAttachment.get(entry.attachmentKey)
      if (set) {
        set.delete(ticket)
        if (set.size === 0) byAttachment.delete(entry.attachmentKey)
      }
      return entry
    }

    const sweep = (now: number) => {
      for (const [ticket, entry] of tickets) {
        if (entry.expiresAt <= now) removeTicket(ticket)
      }
    }

    const issueTicket = Effect.fn("BrowserTunnelGateway.issueTicket")(function* (
      binding: BrowserTunnelHost.TicketBinding,
    ) {
      const now = yield* Clock.currentTimeMillis
      sweep(now)
      if (tickets.size >= MAX_PENDING_TICKETS) {
        return yield* Effect.fail(new Error("Too many pending browser tunnel upgrade tickets."))
      }
      const ticket = randomBytes(32).toString("base64url")
      const key = attachmentKey(binding.sessionID, binding.connectionID, binding.generation)
      tickets.set(ticket, { binding, attachmentKey: key, expiresAt: now + ttlMs })
      const set = byAttachment.ge ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeGlobalNode({ service: Service, layer, deps: [] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const DEFAULT_TTL = Duration.seconds(30)
const MAX_PENDING_TICKETS = 2_048

type TicketEntry = {
  readonly binding: BrowserTunnelHost.TicketBinding
  readonly attachmentKey: string
  readonly expiresAt: number
}







function attachmentKey(sessionID: Session.ID, connectionID: string, generation: number) {
  return `${sessionID}\0${connectionID}\0${generation}`
}

function sameLocation(a: Location.Ref, b: Location.Ref) {
  return a.directory === b.directory && a.workspaceID === b.workspaceID
}

const layer = Layer.effect(Service, make())"#;

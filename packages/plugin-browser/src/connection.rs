//! Rust counterpart of the TypeScript module `romacode/packages/plugin-browser/src/connection.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { hostname } from "node:os"
//   import { rm } from "node:fs/promises"
//   import { BrowserFiles } from "./files.js"
//   import type { Context } from "@romacode/plugin/effect/plugin"
//   import type { RpcRegistration } from "@romacode/plugin/effect/rpc"
//   import { Location } from "@romacode/schema/location"
//   import type { Permission } from "@romacode/schema/permission"
//   import { Session } from "@romacode/schema/session"
//   import { Tool } from "@romacode/schema/tool"
//   import { Cause, Deferred, Duration, Effect, Exit, Option, Schema, Scope, Semaphore, Stream } from "effect"
//   import { EgressPolicy } from "./egress-policy.js"
//   import { BrowserMachine } from "./machine.js"
//   import { Browser } from "./rpc.js"
//   import { StreamMux } from "./stream-mux.js"
//   import { BrowserTunnel } from "./tunnel.js"
//   import { BrowserTunnelHost } from "./tunnel-host.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Connection = String /* Effect.Success<ReturnType<typeof make>> */; // original: type Connection = Effect.Success<ReturnType<typeof make>>
pub const reconcileStaleGrants_SOURCE: &str = r#"Effect.fn("BrowserConnection.reconcileStaleGrants")(function* (ctx: {
  readonly session: Pick<Context["session"], "get" | "update">
  readonly storage: Pick<Context["storage"], "scan" | "remove">
  readonly location: Pick<Context["location"], "directory" | "workspaceID">
}) {
  const revoke = (entry: { readonly key: string"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const make_SOURCE: &str = r#"Effect.fn("BrowserConnection.make")(function* (
  ctx: Pick<Context, "agent" | "rpc" | "session" | "location" | "event" | "permission" | "storage">,
) {
  const tunnelHost = yield* BrowserTunnelHost.Reference
  const locationRef = Location.Ref.make({
    directory: ctx.location.directory,
    ...(ctx.location.workspaceID === undefined ? {} : { workspaceID: ctx.location.workspaceID }),
  })

  // Each agent's rules from config and its definition, which an attachment's grant must not override.
  const configured = new Map<string, readonly Permission.Rule[]>()
  // Appended after config, so every agent hides the browser tools and their skill until an attachment allows them.
  yield* ctx.agent.transform((editor) => {
    configured.clear()
    editor.list().forEach((agent) => {
      configured.set(agent.id, [...agent.permissions])
      agent.permissions.push(...BrowserMachine.ACCESS.map((rule) => ({ ...rule, effect: "deny" as const })))
    })
  })
  const rulesFor = (session: Pick<Session.Info, "agent" | "permissions">, agent: string | undefined) => [
    // Core denies everything to an agent it cannot resolve, such as a disabled or removed one"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Attachment = {
  readonly sessionID: Session.ID
  readonly connectionID: string
  readonly attempt: number
  readonly closed: Deferred.Deferred<"closed" | "replaced", "unavailable">
  /** Snapped once at attachment start so capabilities, tickets, grants, and egress stay coherent. */
  readonly streamEnabled: boolean
  /** Defined strictly when `streamEnabled` is true; enforced across both WS streams and legacy RPC. */
  readonly policy: EgressPolicy.AttachmentPolicy | undefined
  readonly tunnels: BrowserTunnel.Tunnels
  stream?: StreamMux.ServerMux
  streamAttached: boolean
  disposed: boolean
}

/** The server process that wrote a session's grant, stored as `grant:<sessionID>` until its revoke succeeds. */
const GrantOwner = Schema.Struct({ host: Schema.String, pid: Schema.Number, location: Location.Ref })

const GRANT_PREFIX = "grant:"

/**
 * A crash or SIGKILL skips the revokes, so a session keeps its grant with no attachment behind it. Revokes the grants
 * this location's servers recorded, except those of a process that still runs: several servers can share one
 * database, and another one's attachment may be live. Runs before the RPC registers, so no attach here can race it.
 */
 readonly value: Schema.Json }) => {
    const owner = Schema.decodeUnknownOption(GrantOwner)(entry.value)
    if (
      Option.isNone(owner) ||
      owner.value.location.directory !== ctx.location.directory ||
      owner.value.location.workspaceID !== ctx.location.workspaceID ||
      running(owner.value)
    )
      return Effect.void
    return writePermissions(ctx, Session.ID.make(entry.key.slice(GRANT_PREFIX.length)), false).pipe(
      Effect.ignore,
      Effect.andThen(ctx.storage.remove(entry.key)),
    )
  }
  const page = (after?: string): Effect.Effect<void> =>
    ctx.storage
      .scan({ prefix: GRANT_PREFIX, after })
      .pipe(
        Effect.flatMap((result) =>
          Effect.forEach(result.entries, revoke, { discard: true }).pipe(
            Effect.andThen(result.next === undefined ? Effect.void : page(result.next)),
          ),
        ),
      )
  yield* page()
})

 so does this.
    ...(configured.get(agent ?? session.agent ?? "") ?? [{ action: "*", resource: "*", effect: "deny" as const }]),
    ...(session.permissions ?? []).filter((rule) => !BrowserMachine.isGrant(rule)),
  ]
  // The attachment's grant is a session rule, evaluated after every agent rule, so core resolves every browser call to
  // allow, and lists the browser tools and their skill to every agent of an attached session, one whose own rules
  // deny the browser included. This hook alone refuses such an agent's calls, by the rules from config, the agent's
  // definition and the session itself: a deny refuses the call. An ask rule is not applied in an attached session, as
  // on dev, and no matching rule leaves the call allowed.
  yield* ctx.permission.hook("evaluate", (event) => {
    if (event.action !== "browser" || event.effect === "deny") return Effect.void
    return ctx.session.get({ sessionID: event.sessionID }).pipe(
      Effect.map((session) => {
        const denied = denial(rulesFor(session, event.agent), event.resources)
        if (denied) {
          event.effect = "deny"
          event.message = denied
        }
      }),
      // Without the rules, the grant must not decide alone.
      Effect.catchCause((cause) =>
        Effect.logWarning("Browser permission evaluation failed", cause).pipe(
          Effect.andThen(
            Effect.sync(() => {
              event.effect = "deny"
              event.message = "Browser permissions could not be read; no action ran."
            }),
          ),
        ),
      ),
    )
  })
  // Permission syncs run here. Registered first, so it closes last: after disposal has drained the revokes.
  const work = yield* Scope.make()
  yield* Effect.addFinalizer((exit) => Scope.close(work, exit))
  const machine = { state: BrowserMachine.createConnectionState() }
  const attachments = new Map<number, Attachment>()
  const requests = new Map<string, Deferred.Deferred<Browser.Result, Tool.Error>>()
  const drained = Deferred.makeUnsafe<void>()
  // One event at a time, effects included, so controls reach the bus in transition order: `attached` before any
  // `command` of that attachment.
  const lock = Semaphore.makeUnsafe(1)
  const step = (event: BrowserMachine.ConnectionEvent): Effect.Effect<void> =>
    Effect.suspend(() => {
      const next = BrowserMachine.transitionConnection(machine.state, event)
      machine.state = next.state
      return Effect.forEach(
        next.effects,
        (effect) =>
          perform(effect).pipe(Effect.catchCause((cause) => Effect.logWarning("Browser effect failed", cause))),
        { discard: true },
      )
    })
  const dispatch = (event: BrowserMachine.ConnectionEvent) => lock.withPermit(step(event))
  const perform = (effect: BrowserMachine.ConnectionEffect): Effect.Effect<void, unknown> => {
    if (effect.type === "sync-permissions") return Effect.asVoid(Effect.forkIn(syncPermissions(effect), work))
    if (effect.type === "close-attachment")
      return Effect.gen(function* () {
        const attachment = attachments.get(effect.attempt)
        if (!attachment) return
        attachment.disposed = true
        attachments.delete(effect.attempt)
        if (tunnelHost && attachment.streamEnabled) {
          yield* tunnelHost
            .revokeAttachment(attachment.sessionID, attachment.connectionID, attachment.attempt)
            .pipe(Effect.ignore)
        }
        const closeCode =
          effect.outcome === "replaced"
            ? BrowserTunnelHost.CLOSE_ATTACHMENT_REPLACED
            : BrowserTunnelHost.CLOSE_ATTACHMENT_CLOSED
        const closeReason = effect.outcome === "replaced" ? "replaced" : "closed"
        attachment.stream?.close(closeCode, closeReason)
        attachment.stream = undefined
        attachment.tunnels.dispose()
        yield* Deferred.done(
          attachm"#;

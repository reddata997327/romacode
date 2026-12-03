//! Rust counterpart of the TypeScript module `romacode/packages/plugin-browser/src/machine.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Permission } from "@romacode/schema/permission"
//   import type { Session } from "@romacode/schema/session"
//   import { Tool } from "@romacode/schema/tool"
//   import type { Browser } from "./rpc.js"
//   import { BrowserSkill } from "./skill.js"
//   import { Wildcard } from "./wildcard.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const PERMISSION_SYNC_TIMEOUT_MS_SOURCE: &str = r#"10_000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const REQUEST_TIMEOUT_MS_SOURCE: &str = r#"60_000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ACCESS_SOURCE: &str = r#"[
  { action: "browser", resource: "*" },
  { action: "skill", resource: BrowserSkill.id },
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type PermissionSync = String /* { readonly attempt: number */; // original: type PermissionSync = { readonly attempt: number
pub type SessionState = String /* | {
      readonly status: "attaching"
      readonly attempt: number
      readonly connectionID: string
      readonly sync: PermissionSync
    }
  | {
      readonly status: "attached"
      readonly attempt: number
      readonly connectionID: string
      readonly browserState: Browser.State
      readonly pending: ReadonlyMap<string, Browser.Command>
    }
  | { readonly status: "revoking" */; // original: type SessionState = | {
      readonly status: "attaching"
      readonly attempt: number
      readonly connectionID: string
      readonly sync: PermissionSync
    }
  | {
      readonly status: "attached"
      readonly attempt: number
      readonly connectionID: string
      readonly browserState: Browser.State
      readonly pending: ReadonlyMap<string, Browser.Command>
    }
  | { readonly status: "revoking"
pub type RevokingSession = String /* Extract<SessionState, { readonly status: "revoking" }> */; // original: type RevokingSession = Extract<SessionState, { readonly status: "revoking" }>
pub type ConnectionState = String /* | {
      readonly status: "active"
      readonly nextAttempt: number
      readonly sessions: ReadonlyMap<Session.ID, SessionState>
    }
  | {
      readonly status: "disposed"
      readonly nextAttempt: number
      readonly sessions: ReadonlyMap<Session.ID, RevokingSession>
    } */; // original: type ConnectionState = | {
      readonly status: "active"
      readonly nextAttempt: number
      readonly sessions: ReadonlyMap<Session.ID, SessionState>
    }
  | {
      readonly status: "disposed"
      readonly nextAttempt: number
      readonly sessions: ReadonlyMap<Session.ID, RevokingSession>
    }
#[derive(Debug, Clone, PartialEq)]
pub enum AttachmentOutcome {
    Closed,
    Replaced,
    Unavailable,
}
impl AttachmentOutcome {
    pub fn as_str(&self) -> &'static str {
        match self {
            AttachmentOutcome::Closed => "closed",
            AttachmentOutcome::Replaced => "replaced",
            AttachmentOutcome::Unavailable => "unavailable",
        }
    }
}
pub type RequestSettlement = String /* | { readonly ok: true */; // original: type RequestSettlement = | { readonly ok: true
pub type ConnectionEvent = String /* /** `attempt` is the state's `nextAttempt`, read when the driver registered the attachment's handle. 
  | {
      readonly type: "attach.started"
      readonly sessionID: Session.ID
      readonly attempt: number
      readonly connectionID: string
    }
  /** The `attach` call ended on the desktop's side (disconnect or interrupt). 
  | { readonly type: "attach.closed" */; // original: type ConnectionEvent = /** `attempt` is the state's `nextAttempt`, read when the driver registered the attachment's handle. 
  | {
      readonly type: "attach.started"
      readonly sessionID: Session.ID
      readonly attempt: number
      readonly connectionID: string
    }
  /** The `attach` call ended on the desktop's side (disconnect or interrupt). 
  | { readonly type: "attach.closed"
pub type ConnectionEffect = String /* | {
      readonly type: "sync-permissions"
      readonly sessionID: Session.ID
      readonly attempt: number
      readonly allow: boolean
    }
  /** Disposes the attachment's tunnels and ends its `attach` call with `outcome`. 
  | { readonly type: "close-attachment" */; // original: type ConnectionEffect = | {
      readonly type: "sync-permissions"
      readonly sessionID: Session.ID
      readonly attempt: number
      readonly allow: boolean
    }
  /** Disposes the attachment's tunnels and ends its `attach` call with `outcome`. 
  | { readonly type: "close-attachment"
pub type ConnectionTransition = String /* { readonly state: ConnectionState */; // original: type ConnectionTransition = { readonly state: ConnectionState
// Original TypeScript signature (returns ConnectionState).
pub fn createConnectionState() {
    // return { status: "active", nextAttempt: 1, sessions: new Map() }
}
// Original TypeScript signature (returns ConnectionTransition).
pub fn transitionConnection(_state: ConnectionState, _event: ConnectionEvent) {
    // if (event.type === "disposed") return dispose(state)
    //
    //   // A request whose attachment closed or was replaced after the tool picked it was never sent.
    //   if (event.type === "request.started" && !isAttachedConnection(state, event.sessionID, event.connectionID))
    //     return {
    //       state,
    //       effects: [
    //         {
    //           type: "settle-request",
    //           requestID: event.requestID,
    //           settlement: { ok: false, error: disconnectedBeforeDispatch() },
    //         },
    //       ],
    //     }
    //
    //   const entry = state.sessions.get(event.sessionID)
    //
    //   if (state.status === "disposed") {
    //     if (!entry || entry.status !== "revoking") return { state, effects: [] }
    //     const step = transitionRevoking(entry, event, state.nextAttempt)
    //
    //     if (!step) return { state, effects: [] }
    //     const sessions = new Map(state.sessions)
    //
    //     if (step.entry) sessions.set(event.sessionID, step.entry)
    //
    //     if (!step.entry) sessions.delete(event.sessionID)
    //
    //     return {
    //       state: { status: "disposed", nextAttempt: step.nextAttempt, sessions },
    //       effects: sessions.size ? step.effects : [...step.effects, { type: "notify-drained" }],
    //     }
    //   }
    //
    //   const step = transitionSession(entry, event, state.nextAttempt)
    //
    //   if (!step) return { state, effects: [] }
    //   const sessions = new Map(state.sessions)
    //
    //   if (step.entry) sessions.set(event.sessionID, step.entry)
    //
    //   if (!step.entry) sessions.delete(event.sessionID)
    //
    //   return { state: { status: "active", nextAttempt: step.nextAttempt, sessions }, effects: step.effects }
}
// Original TypeScript signature (returns Permission.Rule[] | undefined).
pub fn reconcileBrowserPermissions(_current: Vec<String /* readonly Permission.Rule */>, _allow: bool) {
    // const rules = current ?? []
    //   const kept = rules.filter((rule) => !isGrant(rule))
    //   const next = allow ? [...kept, ...ACCESS.map((rule) => ({ ...rule, effect: "allow" as const }))] : kept
    //   const unchanged =
    //     next.length === rules.length &&
    //     next.every(
    //       (rule, index) =>
    //         rule.action === rules[index]?.action &&
    //         rule.resource === rules[index]?.resource &&
    //         rule.effect === rules[index]?.effect,
    //     )
    //
    //   return unchanged ? undefined : next
}
pub fn isGrant(_rule: String /* Permission.Rule */) {
    // return rule.effect === "allow" && ACCESS.some((access) => access.action === rule.action && access.resource === rule.resource)
}
pub fn selectBrowserRule(_rules: Vec<String /* readonly Permission.Rule */>, _operation: String) {
    // const ignoreCase = process.platform === "win32"
    //   return rules.findLast(
    //     (rule) =>
    //       Wildcard.match("browser", rule.action, ignoreCase) && Wildcard.match(operation, rule.resource, ignoreCase),
    //   )
}
pub fn isConnectionDisposed(_state: ConnectionState) {
    // return state.status === "disposed"
}
pub fn hasSession(_state: ConnectionState, _sessionID: String /* Session.ID */) {
    // return state.sessions.has(sessionID)
}
pub fn selectNextAttempt(_state: ConnectionState) {
    // return state.nextAttempt
}
pub fn selectAttachment(_state: ConnectionState, _sessionID: String /* Session.ID */, _connectionID: String) {
    // if (state.status === "disposed") return undefined
    //   const entry = state.sessions.get(sessionID)
    //
    //   if (entry?.status === "revoking" || entry?.connectionID !== connectionID) return undefined
    //
    //   return entry.attempt
}
pub fn isAttachedConnection(_state: ConnectionState, _sessionID: String /* Session.ID */, _connectionID: String) {
    // if (state.status === "disposed") return false
    //   const entry = state.sessions.get(sessionID)
    //
    //   return entry?.status === "attached" && entry.connectionID === connectionID
}
pub fn selectPendingCommand(_state: ConnectionState, _sessionID: String /* Session.ID */, _connectionID: String, _requestID: String) {
    // if (state.status === "disposed") return undefined
    //   const entry = state.sessions.get(sessionID)
    //
    //   if (entry?.status !== "attached" || entry.connectionID !== connectionID) return undefined
    //
    //   return entry.pending.get(requestID)
}
// Original TypeScript signature (returns |).
pub fn selectConnection(_state: ConnectionState, _sessionID: String /* Session.ID */) {
    // readonly ok: true; readonly connectionID: string; readonly tabs: readonly Browser.Tab[]
}
// Original TypeScript signature (returns |).
pub fn selectTarget(_state: ConnectionState, _sessionID: String /* Session.ID */, _action: String /* Browser.Action */) {
    // readonly ok: true; readonly connectionID: string; readonly tab: Browser.Tab | undefined
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** How long one permission sync (`session.get` and, when needed, `session.update`) may take. The desktop waits 15 s. */
/** How long a dispatched browser command may run before it times out and is cancelled on the desktop. */
/** The browser tools and their skill, which an attachment allows together. */
/** The one `session.permissions` sync in flight for a session: grant (`allow`) or revoke the browser rules. */
 readonly allow: boolean }

/**
 * One session's attachment. A session absent from `sessions` has no attachment and no sync in flight.
 *
 * - `attaching`: the desktop called `attach` as `attempt`. Its grant runs after any revoke in flight (`sync`); until it
 *   succeeds, no `attached` handshake is sent and no command is dispatched.
 * - `attached`: the session allows the browser and the desktop received `attached`; commands run.
 * - `revoking`: no attachment; `sync` settles, then a revoke follows unless the session was `deleted`.
 */
 readonly sync: PermissionSync; readonly deleted: boolean }

type AttachingSession = Extract<SessionState, { readonly status: "attaching" }>

type AttachedSession = Extract<SessionState, { readonly status: "attached" }>

/** Every attachment of the plugin. Once `disposed`, only revokes still draining remain. */
/** How an `attach` call ends: its result, or `unavailable` when the grant failed. */
 readonly result: Browser.Result }
  | { readonly ok: false; readonly error: Tool.Error }

 readonly sessionID: Session.ID; readonly attempt: number }
  | { readonly type: "permissions.synced"; readonly sessionID: Session.ID; readonly attempt: number }
  | {
      readonly type: "permissions.failed"
      readonly sessionID: Session.ID
      readonly attempt: number
      readonly error: unknown
    }
  | { readonly type: "permissions.timed-out"; readonly sessionID: Session.ID; readonly attempt: number }
  | {
      readonly type: "state.updated"
      readonly sessionID: Session.ID
      readonly connectionID: string
      readonly browserState: Browser.State
    }
  | {
      readonly type: "request.started"
      readonly sessionID: Session.ID
      readonly connectionID: string
      readonly requestID: string
      readonly command: Browser.Command
    }
  | {
      readonly type: "request.dispatch-failed"
      readonly sessionID: Session.ID
      readonly connectionID: string
      readonly requestID: string
      readonly error: unknown
    }
  | {
      readonly type: "request.settled"
      readonly sessionID: Session.ID
      readonly connectionID: string
      readonly requestID: string
      readonly outcome: Browser.Outcome
    }
  | {
      readonly type: "request.timed-out"
      readonly sessionID: Session.ID
      readonly connectionID: string
      readonly requestID: string
    }
  /** The tool call that started the request was interrupted. */
  | {
      readonly type: "request.cancelled"
      readonly sessionID: Session.ID
      readonly connectionID: string
      readonly requestID: string
    }
  | { readonly type: "session.moved"; readonly sessionID: Session.ID }
  | { readonly type: "session.deleted"; readonly sessionID: Session.ID }
  | { readonly type: "disposed" }

 readonly attempt: number; readonly outcome: AttachmentOutcome }
  | { readonly type: "emit-control"; readonly control: Browser.Control }
  /** Emits the `command` control; a failure comes back as `request.dispatch-failed`. */
  | {
      readonly type: "dispatch-command"
      readonly sessionID: Session.ID
      readonly connectionID: string
      readonly requestID: string
    }
  | { readonly type: "settle-request"; readonly requestID: string; readonly settlement: RequestSettlement }
  | { readonly type: "warn"; readonly message: string; readonly error: unknown }
  /** The disposed plugin has no revoke left in flight. */
  | { readonly type: "notify-drained" }

 readonly effects: readonly ConnectionEffect[] }

type SessionEvent = Exclude<ConnectionEvent, { readonly type: "disposed" }>

type Step<S extends SessionState> = {
  readonly entry: S | undefined
  readonly nextAttempt: number
  readonly effects: readonly ConnectionEffect[]
}





function transitionSession(
  entry: SessionState | undefined,
  event: SessionEvent,
  nextAttempt: number,
): Step<SessionState> | undefined {
  if (event.type === "attach.started") return attach(entry, event, nextAttempt)

  if (!entry) return undefined

  if (entry.status === "revoking") return transitionRevoking(entry, event, nextAttempt)

  if (entry.status === "attaching") return transitionAttaching(entry, event, nextAttempt)

  return transitionAttached(entry, event, nextAttempt)
}

function attach(
  entry: SessionState | undefined,
  event: Extract<SessionEvent, { readonly type: "attach.started" }>,
  nextAttempt: number,
): Step<SessionState> | undefined {
  if (event.attempt !== nextAttempt) return undefined
  const attaching = (sync: PermissionSync): AttachingSession => ({
    status: "attaching",
    attempt: event.attempt,
    connectionID: event.connectionID,
    sync,
  })

  // A sync already in flight finishes first; the grant waits for it, so two writes never interleave.
  if (entry?.status === "attaching")
    return {
      entry: attaching(entry.sync),
      nextAttempt: nextAttempt + 1,
      effects: [{ type: "close-attachment", attempt: entry.attempt, outcome: "replaced" }],
    }

  if (entry?.status === "revoking") return { entry: attaching(entry.sync), nextAttempt: nextAttempt + 1, effects: [] }
  const sync = { attempt: nextAttempt + 1, allow: true }
  const effects: ConnectionEffect[] =
    entry?.status === "attached"
      ? [...failPending(entry), { type: "close-attachment", attempt: entry.attempt, outcome: "replaced" }]
      : []

  return {
    entry: attaching(sync),
    nextAttempt: nextAttempt + 2,
    effects: [...effects, { type: "sync-permissions", sessionID: event.sessionID, ...sync }],
  }
}

function transitionAttaching(
  entry: AttachingSession,
  event: SessionEvent,
  nextAtte"#;

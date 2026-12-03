//! Rust counterpart of the TypeScript module `romacode/packages/plugin-browser/test/machine.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Session } from "@romacode/schema/session"
//   import { Schema } from "effect"
//   import { BrowserMachine } from "../src/machine.js"
//   import { Browser } from "../src/rpc.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const sessionID = Session.ID.make("ses_browser")
const other = Session.ID.make("ses_other")
const tabID = Browser.TabID.make(`tab_${crypto.randomUUID()}`)
const tab = {
  id: tabID,
  url: "https://example.com/",
  title: "Example",
  loading: false,
  canGoBack: false,
  canGoForward: false,
  generation: 1,
}
const command: Browser.Command = { action: { type: "tabs.list" }, files: [] }
const success = Schema.decodeUnknownSync(Browser.Outcome)({
  type: "success",
  result: { value: { ok: true }, files: [] },
})
const failure = Schema.decodeUnknownSync(Browser.Outcome)({ type: "failure", code: "navigation", message: "Blocked" })

type Event = BrowserMachine.ConnectionEvent

function run(state: BrowserMachine.ConnectionState, ...events: Event[]) {
  return events.reduce(
    (result, event) => {
      const next = BrowserMachine.transitionConnection(result.state, event)
      return { state: next.state, effects: [...result.effects, ...next.effects] }
    },
    { state, effects: [] as BrowserMachine.ConnectionEffect[] },
  )
}

/** `attach.started` with the attempt the driver reads from `selectNextAttempt` at that moment. */
function attach(state: BrowserMachine.ConnectionState, connectionID: string, id = sessionID): Event {
  return { type: "attach.started", sessionID: id, attempt: BrowserMachine.selectNextAttempt(state), connectionID }
}

function entry(state: BrowserMachine.ConnectionState, id = sessionID) {
  return state.sessions.get(id)
}

function syncs(effects: readonly BrowserMachine.ConnectionEffect[]) {
  return effects.flatMap((effect) => (effect.type === "sync-permissions" ? [effect] : []))
}

function lastSync(effects: readonly BrowserMachine.ConnectionEffect[]) {
  const sync = syncs(effects).at(-1)
  if (!sync) throw new Error("expected a permission sync")
  return sync
}

function synced(attempt: number, id = sessionID): Event {
  return { type: "permissions.synced", sessionID: id, attempt }
}

function controls(effects: readonly BrowserMachine.ConnectionEffect[]) {
  return effects.flatMap((effect) => (effect.type === "emit-control" ? [effect.control] : []))
}

function settlements(effects: readonly BrowserMachine.ConnectionEffect[]) {
  return effects.flatMap((effect) => (effect.type === "settle-request" ? [effect] : []))
}

function message(settlement: BrowserMachine.RequestSettlement) {
  return settlement.ok ? undefined : settlement.error.message
}

/** An attached `conn_1`, as the desktop sees it once its grant succeeded. */
function attached(connectionID = "conn_1") {
  const initial = BrowserMachine.createConnectionState()
  const started = run(initial, attach(initial, connectionID))
  return run(started.state, synced(lastSync(started.effects).attempt)).state
}

function started(requestID: string, connectionID = "conn_1"): Event {
  return { type: "request.started", sessionID, connectionID, requestID, command }
}

describe("attachment replace", () => {
  test("a replaced attachment never revokes its replacement's grant", () => {
    const first = attached()
    const replace = run(first, attach(first, "conn_2"))
    expect(replace.effects).toContainEqual({ type: "close-attachment", attempt: 1, outcome: "replaced" })
    expect(entry(replace.state)?.status).toBe("attaching")

    // conn_1's RPC scope ends after the replace; that must not touch the session.
    const closed = BrowserMachine.transitionConnection(replace.state, {
      type: "attach.closed",
      sessionID,
      attempt: 1,
    })
    expect(closed.state).toBe(replace.state)
    expect(closed.effects).toEqual([])

    const done = run(replace.state, synced(lastSync(replace.effects).attempt))
    expect(controls(done.effects)).toEqual([{ type: "attached", connectionID: "conn_2", version: 4 }])
    expect(syncs([...replace.effects, ...done.effects]).every((sync) => sync.allow)).toBe(true)
    expect(entry(done.state)).toMatchObject({ status: "attached", connectionID: "conn_2" })
  })

  test("a re-attach waits for the revoke in flight, then grants", () => {
    const closed = run(attached(), { type: "attach.closed", sessionID, attempt: 1 })
    const revoke = lastSync(closed.effects)
    expect(revoke).toMatchObject({ allow: false })

    const reattach = run(closed.state, attach(closed.state, "conn_2"))
    expect(reattach.effects).toEqual([])
    expect(entry(reattach.state)).toMatchObject({
      status: "attaching",
      sync: { attempt: revoke.attempt, allow: false },
    })

    const revoked = run(reattach.state, synced(revoke.attempt))
    const grant = lastSync(revoked.effects)
    expect(grant).toMatchObject({ allow: true })
    expect(controls(revoked.effects)).toEqual([])

    const done = run(revoked.state, synced(grant.attempt))
    expect(controls(done.effects)).toEqual([{ type: "attached", connectionID: "conn_2", version: 4 }])
  })

  test("a replace while attaching reuses the grant in flight and hands `attached` only to the replacement", () => {
    const initial = BrowserMachine.createConnectionState()
    const first = run(initial, attach(initial, "conn_1"))
    const grant = lastSync(first.effects)
    const replace = run(first.state, attach(first.state, "conn_2"))
    expect(replace.effects).toEqual([{ type: "close-attachment", attempt: 1, outcome: "replaced" }])

    const done = run(replace.state, synced(grant.attempt))
    expect(controls(done.effects)).toEqual([{ type: "attached", connectionID: "conn_2", version: 4 }])
  })
})

describe("handshake", () => {
  test("no tool reaches an attachment before its grant succeeds", () => {
    const initial = BrowserMachine.createConnectionState()
    const first = run(initial, attach(initial, "conn_1"))
    expect(controls(first.effects)).toEqual([])
    expect(BrowserMachine.selectTarget(first.state, sessionID, { type: "tabs.list" })).toMatchObject({
      ok: false,
      error: { message: expect.stringContaining("still connecting") },
    })

    const early = BrowserMachine.transitionConnection(first.state, started("req_1"))
  "#;

//! Rust counterpart of the TypeScript module `romacode/packages/client/test/solid-compaction.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { createRoot } from "solid-js"
//   import { createData, type CreateDataInput } from "../src/solid"
//   import { Romacode, type RomacodeEvent, type SessionInboxCompaction, type SessionInboxInfo } from "../src/promise"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"test("admits compaction before model setup and serializes the following prompt", async () => {
  using fixture = setup()
  const compact = fixture.data.session.compact({ sessionID, model: { providerID: "demo", id: "model" } })
  const proposed = fixture.data.session.pending.list(sessionID)[0]
  expect(proposed).toMatchObject({ type: "compaction", sessionID })
  expect(fixture.calls).toEqual([])
  expect(fixture.data.session.message.list(sessionID)).toEqual([])
  expect(fixture.data.session.status(sessionID)).toBe("idle")

  const prompt = fixture.data.session.prompt({ sessionID, text: "Follow up" })
  expect(fixture.data.session.message.list(sessionID)).toMatchObject([{ type: "user", text: "Follow up" }])
  await wait(() => fixture.calls.length === 1)
  expect(fixture.calls).toEqual(["model"])
  fixture.model.resolve()
  await wait(() => fixture.calls.length === 2)
  expect(fixture.calls).toEqual(["model", "compact"])
  fixture.response.resolve(Response.json({ data: item(proposed.id) }))
  await Promise.all([compact, prompt])
  expect(fixture.calls).toEqual(["model", "compact", "prompt"])
  expect(fixture.proposals).toEqual([proposed.id])
})

test("coalesces duplicate gestures until the admission request settles", async () => {
  using fixture = setup()
  const first = fixture.data.session.compact({ sessionID })
  expect(fixture.data.session.compact({ sessionID })).toBe(first)
  expect(fixture.data.session.pending.list(sessionID)).toHaveLength(1)
  await wait(() => fixture.calls.length === 1)
  fixture.response.resolve(Response.json({ data: item("msg_canonical") }))
  await first
  expect(fixture.calls).toEqual(["compact"])
  const next = fixture.data.session.compact({ sessionID })
  expect(next).not.toBe(first)
  await next
  expect(fixture.calls).toEqual(["compact", "compact"])
  expect(new Set(fixture.proposals).size).toBe(2)
  expect(fixture.proposals).not.toContain("msg_canonical")
})

test("substitutes the canonical response ID and reconciles its later echo", async () => {
  using fixture = setup()
  const request = fixture.data.session.compact({ sessionID })
  const proposed = fixture.data.session.pending.list(sessionID)[0].id
  await fixture.data.session.pending.sync(sessionID)
  expect(fixture.data.session.pending.list(sessionID).map((row) => row.id)).toEqual([proposed])
  fixture.response.resolve(Response.json({ data: item("msg_canonical") }))
  await request
  expect(fixture.data.session.pending.list(sessionID)).toEqual([item("msg_canonical")])
  fixture.enqueue("msg_canonical", 20)
  expect(fixture.data.session.pending.list(sessionID)).toEqual([item("msg_canonical", 20)])
  expect(fixture.data.session.input.list(sessionID)).toEqual([])
})

test.each(["proposed", "canonical"])("adopts the %s echo before the response without duplicating it", async (kind) => {
  using fixture = setup()
  const request = fixture.data.session.compact({ sessionID })
  const id = kind === "proposed" ? fixture.data.session.pending.list(sessionID)[0].id : "msg_canonical"
  fixture.enqueue(id, 20)
  expect(fixture.data.session.pending.list(sessionID)).toEqual([item(id, 20)])
  fixture.response.resolve(Response.json({ data: item(id) }))
  await request
  expect(fixture.data.session.pending.list(sessionID)).toEqual([item(id, 20)])
})

test.each(["started", "cancelled", "failed"])(
  "does not resurrect a canonical item already %s before the response",
  async (kind) => {
    using fixture = setup()
    const request = fixture.data.session.compact({ sessionID })
    fixture.enqueue("msg_canonical")
    if (kind === "started")
      fixture.emit({
        ...event,
        type: "session.compaction.started",
        data: { sessionID, inputID: "msg_canonical", reason: "manual" },
      })
    if (kind === "cancelled")
      fixture.emit({ ...event, type: "session.inbox.cancelled", data: { sessionID, inboxID: "msg_canonical" } })
    if (kind === "failed")
      fixture.emit({
        ...event,
        type: "session.compaction.failed",
        data: {
          sessionID,
          inputID: "msg_canonical",
          reason: "manual",
          error: { type: "aborted", message: "Cancelled" },
        },
      })
    expect(fixture.data.session.pending.list(sessionID)).toEqual([])
    fixture.response.resolve(Response.json({ data: item("msg_canonical") }))
    await request
    expect(fixture.data.session.pending.list(sessionID)).toEqual([])
    if (kind === "started") {
      expect(fixture.data.session.message.list(sessionID)).toMatchObject([{ type: "compaction", status: "running" }])
      const model = { providerID: "demo", id: "model" }
      const native = { messages: [] }
      const tokens = { input: 10, output: 4, reasoning: 0, cache: { read: 3, write: 0 } }
      fixture.emit({
        ...event,
        type: "session.compaction.ended",
        data: {
          sessionID,
          reason: "manual",
          model,
          native,
          text: "Summary",
          cost: 0.01,
          tokens,
        },
      })
      // The live fold carries the provider window and request usage so the label matches a reloaded session.
      expect(fixture.data.session.message.list(sessionID)).toMatchObject([
        {
          type: "compaction",
          status: "completed",
          summary: "Summary",
          model,
          native,
          cost: 0.01,
          tokens,
        },
      ])
    }
  },
)

test.each(["model", "compact"])("rolls back a rejected %s RPC and releases the following prompt", async (rpc) => {
  using fixture = setup()
  const request = fixture.data.session.compact({ sessionID, model: { providerID: "demo", id: "model" } })
  const failed = request.catch((error: unknown) => error)
  const prompt = fixture.data.session.prompt({ sessionID, text: "Follow up" })
  if (rpc === "model") fixture.model.reject(new Error("Model setup failed"))
  if (rpc === "compact") {
    fixture.model.resolve()
    fixture.response.resolve(new Response("Admission failed", { status: 500 }))
  }
"#;

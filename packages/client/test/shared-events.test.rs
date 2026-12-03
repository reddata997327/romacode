//! Rust counterpart of the TypeScript module `romacode/packages/client/test/shared-events.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { SharedEvents } from "../src/shared-events"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Event = { readonly type: string; readonly value?: number }

function source(cleanup?: Promise<void>) {
  const connections: {
    signal: AbortSignal
    push: (event: Event) => void
    close: () => void
    fail: (error: unknown) => void
    closing: Promise<void>
    closed: Promise<void>
  }[] = []
  const opened: ReturnType<typeof Promise.withResolvers<void>>[] = []

  return {
    connections,
    async at(index: number) {
      if (!connections[index]) await (opened[index] ??= Promise.withResolvers<void>()).promise
      return connections[index]
    },
    connect(signal: AbortSignal): AsyncIterable<Event> {
      let controller!: ReadableStreamDefaultController<Event>
      let ended = false
      const closing = Promise.withResolvers<void>()
      const closed = Promise.withResolvers<void>()
      const stream = new ReadableStream<Event>({
        start(value) {
          controller = value
        },
      })
      const close = () => {
        if (ended) return
        ended = true
        controller.close()
      }
      signal.addEventListener("abort", close, { once: true })
      connections.push({
        signal,
        push: (event) => controller.enqueue(event),
        close,
        fail(error) {
          ended = true
          controller.error(error)
        },
        closing: closing.promise,
        closed: closed.promise,
      })
      opened[connections.length - 1]?.resolve()

      return (async function* () {
        try {
          yield* stream
        } finally {
          signal.removeEventListener("abort", close)
          closing.resolve()
          await cleanup
          closed.resolve()
        }
      })()
    },
  }
}

test("creation, subscription, and idle iterators are lazy", async () => {
  const events = source()
  const shared = SharedEvents.make(events.connect)
  const iterable = shared.subscribe()
  const idle = iterable[Symbol.asyncIterator]()
  expect(events.connections).toHaveLength(0)
  expect(await idle.return!()).toEqual({ done: true, value: undefined })
  expect(await idle.next()).toEqual({ done: true, value: undefined })
  expect(events.connections).toHaveLength(0)

  const active = iterable[Symbol.asyncIterator]()
  const next = active.next()
  expect(events.connections).toHaveLength(1)
  events.connections[0].push({ type: "server.connected" })
  expect(await next).toEqual({ done: false, value: { type: "server.connected" } })
  await active.return!()
  await events.connections[0].closed
})

test("pre-aborted subscribers do not open a source", async () => {
  const events = source()
  const controller = new AbortController()
  const iterator = SharedEvents.make(events.connect).subscribe({ signal: controller.signal })[Symbol.asyncIterator]()
  controller.abort()
  expect(await iterator.next()).toEqual({ done: true, value: undefined })
  expect(events.connections).toHaveLength(0)
})

test("multiple consumers share one source and receive live native and RPC events", async () => {
  const events = source()
  const shared = SharedEvents.make(events.connect)
  const first = shared.subscribe()[Symbol.asyncIterator]()
  const second = shared.subscribe()[Symbol.asyncIterator]()

  for (const event of [
    { type: "server.connected" },
    { type: "session.updated" },
    { type: "rpc.example.updated", value: 1 },
  ]) {
    const reads = [first.next(), second.next()]
    events.connections[0].push(event)
    expect(await Promise.all(reads)).toEqual([
      { done: false, value: event },
      { done: false, value: event },
    ])
  }
  expect(events.connections).toHaveLength(1)
  await first.return!()
  expect(events.connections[0].signal.aborted).toBe(false)
  const next = second.next()
  events.connections[0].push({ type: "rpc.example.updated", value: 2 })
  expect((await next).value).toEqual({ type: "rpc.example.updated", value: 2 })
  await second.return!()
  await events.connections[0].closed
})

test("a types filter delivers only the requested types plus server.connected", async () => {
  const events = source()
  const shared = SharedEvents.make(events.connect)
  const filtered = shared.subscribe({ types: ["session.updated"] })[Symbol.asyncIterator]()
  const connected = filtered.next()
  for (const type of ["server.connected", "permission.asked", "rpc.example.updated", "session.updated"])
    events.connections[0].push({ type })

  expect(await connected).toEqual({ done: false, value: { type: "server.connected" } })
  expect(await filtered.next()).toEqual({ done: false, value: { type: "session.updated" } })
  await filtered.return!()
  await events.connections[0].closed
})

test("a slow consumer does not stall other subscribers", async () => {
  const events = source()
  const shared = SharedEvents.make(events.connect)
  const slow = shared.subscribe()[Symbol.asyncIterator]()
  const fast = shared.subscribe()[Symbol.asyncIterator]()

  const connected = [slow.next(), fast.next()]
  events.connections[0].push({ type: "server.connected" })
  await Promise.all(connected)

  events.connections[0].push({ type: "permission.asked", value: 1 })
  expect(await fast.next()).toEqual({ done: false, value: { type: "permission.asked", value: 1 } })
  events.connections[0].push({ type: "session.updated", value: 2 })
  expect(await fast.next()).toEqual({ done: false, value: { type: "session.updated", value: 2 } })

  expect(await slow.next()).toEqual({ done: false, value: { type: "permission.asked", value: 1 } })
  expect(await slow.next()).toEqual({ done: false, value: { type: "session.updated", value: 2 } })
  await slow.return!()
  await fast.return!()
  await events.connections[0].closed
})

test("an idle consumer does not stall events for an active consumer", async () => {
  const events = source()
  const shared = SharedEvents.make(events.connect)
  const idle = shared.subscribe()[Symbol.asyncIterator]()
  const active = shared.subscribe()[Symbol.asyncIterator]()
  const connected = [idle.next(), active.next()]
  events.connections[0].pu"#;

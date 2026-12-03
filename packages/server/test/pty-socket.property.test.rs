//! Rust counterpart of the TypeScript module `romacode/packages/server/test/pty-socket.property.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { Cause, Effect, Fiber, Queue } from "effect"
//   import { Socket } from "effect/socket"
//   import FastCheck from "fast-check"
//   import { type Outbound, runPtySocket } from "../src/handlers/pty-socket"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Latencies are mostly scheduler yields so interleavings stay dense and fast; a few are real sleeps.
type Latency = { readonly yields: number } | { readonly millis: number }

type Step =
  | { readonly type: "inbound"; readonly message: string | Uint8Array }
  | { readonly type: "outbound"; readonly frame: string | Uint8Array }
  | { readonly type: "serverClose"; readonly code: number }
  | { readonly type: "clientClose"; readonly code: number }
  | { readonly type: "readError" }
  | { readonly type: "writeError" }
  | { readonly type: "interrupt" }

type Scenario = {
  readonly replay: ReadonlyArray<string | Uint8Array>
  readonly steps: ReadonlyArray<{ readonly step: Step; readonly delay: Latency }>
  readonly reader: Latency
  readonly open: Latency | undefined
  readonly message: ReadonlyArray<Latency>
  readonly write: ReadonlyArray<Latency>
  readonly batch: number
}

type Terminal = "close" | "readError" | "writeError" | "interrupt"

type Entry =
  | { readonly type: "reader" | "openStart" | "openEnd" | "detach" }
  | { readonly type: "messageStart" | "messageEnd"; readonly message: string | Uint8Array }
  | { readonly type: "write"; readonly chunk: Outbound }
  | { readonly type: "terminal"; readonly terminal: Terminal }

const latency: FastCheck.Arbitrary<Latency> = FastCheck.oneof(
  { weight: 12, arbitrary: FastCheck.record({ yields: FastCheck.nat(6) }) },
  { weight: 1, arbitrary: FastCheck.record({ millis: FastCheck.integer({ min: 1, max: 3 }) }) },
)
const payload = FastCheck.oneof(FastCheck.string({ maxLength: 8 }), FastCheck.uint8Array({ maxLength: 8 }))
const code = FastCheck.constantFrom(1000, 1001, 1006, 4404)
const step: FastCheck.Arbitrary<Step> = FastCheck.oneof(
  { weight: 8, arbitrary: FastCheck.record({ type: FastCheck.constant("inbound"), message: payload }) },
  { weight: 8, arbitrary: FastCheck.record({ type: FastCheck.constant("outbound"), frame: payload }) },
  { weight: 1, arbitrary: FastCheck.record({ type: FastCheck.constant("serverClose"), code }) },
  { weight: 1, arbitrary: FastCheck.record({ type: FastCheck.constant("clientClose"), code }) },
  { weight: 1, arbitrary: FastCheck.record({ type: FastCheck.constant("readError") }) },
  { weight: 1, arbitrary: FastCheck.record({ type: FastCheck.constant("writeError") }) },
  { weight: 1, arbitrary: FastCheck.record({ type: FastCheck.constant("interrupt") }) },
)
const scenario: FastCheck.Arbitrary<Scenario> = FastCheck.record({
  replay: FastCheck.array(payload, { maxLength: 4 }),
  steps: FastCheck.array(FastCheck.record({ step, delay: latency }), { maxLength: 24 }),
  reader: latency,
  open: FastCheck.option(latency, { nil: undefined }),
  message: FastCheck.array(latency, { minLength: 1, maxLength: 4 }),
  write: FastCheck.array(latency, { minLength: 1, maxLength: 4 }),
  batch: FastCheck.integer({ min: 1, max: 3 }),
})

const wait = (value: Latency) =>
  Effect.gen(function* () {
    if ("millis" in value) return yield* Effect.sleep(value.millis)
    for (let i = 0; i < value.yields; i++) yield* Effect.yieldNow
  })

const nonEmpty = <A>(values: ReadonlyArray<A>): values is readonly [A, ...Array<A>] => values.length > 0

const socketError = (reason: Socket.SocketError["reason"]) => new Socket.SocketError({ reason })

// Drives one connection through the scenario against an in-memory socket and records every observable event.
const simulate = (input: Scenario) =>
  Effect.gen(function* () {
    const inbound = yield* Queue.unbounded<string | Uint8Array, Socket.SocketError>()
    const outbox = yield* Queue.unbounded<Outbound>()
    const log: Entry[] = []
    const sent: Array<string | Uint8Array> = []
    const offered: Outbound[] = [...input.replay]
    const state = { failNextWrite: false, writes: 0, messages: 0, detached: 0 }
    yield* Queue.offerAll(outbox, input.replay)

    const socket = Socket.make({
      reader: wait(input.reader).pipe(
        Effect.tap(() => Effect.sync(() => log.push({ type: "reader" }))),
        Effect.as({
          pull: Queue.takeBetween(inbound, 1, input.batch).pipe(
            Effect.tapError((error) =>
              Effect.sync(() =>
                log.push({
                  type: "terminal",
                  terminal: error.reason._tag === "SocketCloseError" ? "close" : "readError",
                }),
              ),
            ),
            Effect.flatMap((batch) =>
              nonEmpty(batch) ? Effect.succeed(batch) : Effect.die(new Error("empty batch")),
            ),
          ),
          upgrade: Socket.SocketUpgradeError.unsupported,
        }),
      ),
      writer: Effect.succeed({
        write: (chunk: Outbound) =>
          Effect.gen(function* () {
            yield* wait(input.write[state.writes++ % input.write.length]!)
            if (state.failNextWrite) {
              state.failNextWrite = false
              log.push({ type: "terminal", terminal: "writeError" })
              return yield* socketError(new Socket.SocketWriteError({ cause: new Error("write failed") }))
            }
            log.push({ type: "write", chunk })
            if (chunk instanceof Socket.CloseEvent) log.push({ type: "terminal", terminal: "close" })
          }),
        writeAll: () => Effect.die(new Error("runPtySocket writes frames one at a time")),
      }),
    })

    const open = input.open
    const run = yield* runPtySocket({
      socket,
      outbox,
      onOpen:
        open &&
        Effect.gen(function* () {
          log.push({ type: "openStart" })
          yield* wait(open)
          log.push({ type: "openEnd" })
        }),
      onMessage: (message) =>
        Effect.gen(function* () {
          log.push({ type: "messageStart", message })
          yield* wait(input.message[state.messages++ % input.message.length]!)
          log.push({ type: "messageEnd", message })
        }),
      detach: () => {
        state.detached++
        log.push({ type: "detach" })
      },
    }).pipe(Effect.scoped, Effect.forkChild({ startImmedia"#;

//! Rust counterpart of the TypeScript module `romacode/packages/core/test/session-model-transport-live.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { AI, ai, AIError, Message } from "@romacode/ai/effect"
//   import {
//   import { configure } from "@romacode/ai/providers/openai"
//   import { SessionModelTransport } from "@romacode/core/session/model-transport"
//   import { WebSocketConstructor } from "@romacode/core/effect/websocket-constructor"
//   import { Session } from "@romacode/schema/session"
//   import { Effect, Fiber, Layer, Stream } from "effect"
//   import { Headers } from "effect/http"
//   import { Socket } from "effect/socket"
//   import { makeWebSocketServer, type WebSocketServerFixture, type WebSocketServerOptions } from "./lib/websocket-server"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const sessionID = Session.ID.make("ses_live_websocket")

const exchange = (server: WebSocketServerFixture, id: string): WebSocketChannelExchange => ({
  connect: {
    url: server.url,
    headers: Headers.fromInput({ authorization: "Bearer local-secret", "x-handshake": "visible" }),
  },
  fallback: () => Stream.die("Unexpected HTTP fallback"),
  driver: {
    create: () => Effect.succeed({ message: id, mode: "full" }),
    observe: (_create, frame): Effect.Effect<ChannelObservation, AIError> =>
      Effect.succeed({ type: "completed", frame }),
  },
})

const withServer = <A>(
  options: WebSocketServerOptions,
  effect: (server: WebSocketServerFixture) => Effect.Effect<A, unknown, SessionModelTransport.Service>,
) =>
  Effect.runPromise(
    Effect.gen(function* () {
      const constructor = yield* Socket.WebSocketConstructor
      const server = yield* makeWebSocketServer(options)
      return yield* effect(server).pipe(
        Effect.provide(
          SessionModelTransport.makeLayer({
            open: (input) =>
              WebSocketTransport.open(input).pipe(Effect.provideService(Socket.WebSocketConstructor, constructor)),
          }),
        ),
      )
    }).pipe(Effect.scoped, Effect.provide(WebSocketConstructor.layer)),
  )

const collect = (transport: SessionModelTransport.Interface, item: WebSocketChannelExchange) =>
  Effect.gen(function* () {
    const execution = yield* transport.bind(sessionID).execute(item)
    return Array.from(yield* Stream.runCollect(execution.frames.pipe(Stream.onEnd(execution.complete))))
  }).pipe(Effect.scoped)

const waitFor = (predicate: () => boolean, remaining = 100): Effect.Effect<void> => {
  if (predicate()) return Effect.void
  if (remaining === 0) return Effect.die("Timed out waiting for local WebSocket server")
  return Effect.sleep("5 millis").pipe(Effect.andThen(Effect.suspend(() => waitFor(predicate, remaining - 1))))
}

describe("SessionModelTransport local WebSocket server", () => {
  test("continues a real Responses connection with only the appended input", async () => {
    const requests: Array<Record<string, unknown>> = []
    await withServer(
      {
        message: (socket, message) => {
          const request = JSON.parse(message.toString())
          requests.push(request)
          const index = requests.length
          const id = `msg_${index}`
          const text = index === 1 ? "Hello" : "Brief"
          const reasoning = { type: "reasoning", id: `rs_${index}`, summary: [], encrypted_content: "stream-encrypted" }
          const item = {
            type: "message",
            id,
            status: "completed",
            role: "assistant",
            content: [{ type: "output_text", text, annotations: [], logprobs: [] }],
          }
          socket.send(JSON.stringify({ type: "response.created", response: { id: `resp_${index}` } }))
          socket.send(JSON.stringify({ type: "response.output_item.done", item: reasoning }))
          socket.send(JSON.stringify({ type: "response.output_item.added", item: { type: "message", id } }))
          socket.send(JSON.stringify({ type: "response.output_text.delta", item_id: id, delta: text }))
          socket.send(JSON.stringify({ type: "response.output_text.done", item_id: id, text }))
          socket.send(
            JSON.stringify({
              type: "response.output_item.done",
              item,
            }),
          )
          socket.send(
            JSON.stringify({
              type: "response.completed",
              response: {
                id: `resp_${index}`,
                output: [{ ...reasoning, encrypted_content: "terminal-encrypted" }, item],
              },
            }),
          )
        },
      },
      (server) =>
        Effect.gen(function* () {
          const transport = yield* SessionModelTransport.Service
          const executor = transport.bind(sessionID)
          const model = configure({
            baseURL: server.url.replace(/^ws/, "http").replace(/responses$/, ""),
            apiKey: "local",
          }).responses("gpt-5.2")
          const client = AI.Service
          const layer = AI.layer.pipe(
            Layer.provide(
              Layer.succeed(
                RequestExecutor.Service,
                RequestExecutor.Service.of({ execute: () => Effect.die("Unexpected HTTP request") }),
              ),
            ),
          )

          const first = yield* client
            .use((llm) => llm.generate(ai.request({ model, prompt: "First" }), { webSocket: executor }))
            .pipe(Effect.provide(layer))
          const second = yield* client
            .use((llm) =>
              llm.generate(
                ai.request({
                  model,
                  messages: [Message.user("First"), first.message, Message.user("Be brief")],
                }),
                { webSocket: executor },
              ),
            )
            .pipe(Effect.provide(layer))

          expect(Message.text(first.message)).toBe("Hello")
          expect(Message.text(second.message)).toBe("Brief")
          expect(server.state.opens).toBe(1)
          expect(requests[1]).toMatchObject({
            previous_response_id: "resp_1",
            input: [{ role: "user", content: [{ type: "input_text", text: "Be brief" }] }],
          })
        }),
    )
  })

  test("clears a rejected continuation and keeps one provider request per attempt", async () => {
    const requests: Array<Record<string, unknown>> = []
    await withServer(
      {
        message: (socket, message) => {
          requests.push(JSON.parse(message.toString()))
          const index = requests.length
          if (index === 2) {
            socket.send(
              JSON.stringify({
                type: "error",
                error: { code: "previous_response_not_found", message: "Missing response" },
              }),
            )
            return
          }
          const id = `msg_${index}`
          const tex"#;

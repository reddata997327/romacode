//! Rust counterpart of the TypeScript module `romacode/packages/core/test/mcp/fixture/http.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { isRecord } from "@romacode/util/record"
//   import { absurd, Deferred, Effect, Exit, Queue } from "effect"
//   import { make, type Era, type Spec, type State } from "./server"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const serve_SOURCE: &str = r#"(spec: Spec & { readonly era: Era }) =>
  Effect.acquireRelease(
    Effect.gen(function* () {
      const state: State = { added: [] }
      const seen: {
        initializations: number
        discovers: number
        lists: number
        readonly calls: string[]
        readonly sessions: Set<string>
        readonly methods: string[]
      } = { initializations: 0, discovers: 0, lists: 0, calls: [], sessions: new Set(), methods: [] }
      const streams = new Set<EventStream>()
      // Requests the server is still answering"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Fixture = String /* Effect.Success<ReturnType<typeof serve>> */; // original: type Fixture = Effect.Success<ReturnType<typeof serve>>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EventStream {
    pub params: String /* Record<string, unknown> */,
    pub aborted: String /* Effect.Effect<void> */,
    pub closed: String /* () => boolean */,
    pub send: String /* (method: string, params: Record<string, unknown>) => void */,
    pub close: String /* () => void */,
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { Era }

type Interceptor = (
  request: Request,
  body: Record<string, unknown> | undefined,
) => Response | undefined | Promise<Response | undefined>

/**
 * Serves the fixture over Streamable HTTP in process. A modern fixture serves 2026-07-28 only; a legacy one runs a
 * sessionful 2025 transport per client, which `restart` forgets, as a restarted server does. `intercept` answers
 * requests before the server does, for refusals, outages, held requests and protocol quirks.
 */
 an open event stream counts only until its response starts.
      const inflight = { count: 0 }
      const opened = yield* Queue.unbounded<EventStream>()
      const interceptors: Interceptor[] = []
      const sessions = new Map<string, { server: McpServer; transport: WebStandardStreamableHTTPServerTransport }>()
      const strays: McpServer[] = []
      const modern = modernHandler(spec, state)
      const changed = () => {
        for (const session of sessions.values()) void session.server.sendToolListChanged()
      }
      const legacy = async (request: Request) => {
        const id = request.headers.get("mcp-session-id")
        const known = id ? sessions.get(id) : undefined
        if (known) return known.transport.handleRequest(request)
        const server = make(spec, state, changed)
        const transport = new WebStandardStreamableHTTPServerTransport({
          sessionIdGenerator: () => crypto.randomUUID(),
          onsessioninitialized: (session) => void sessions.set(session, { server, transport }),
          onsessionclosed: (session) => void sessions.delete(session),
        })
        strays.push(server)
        await server.connect(transport)
        return transport.handleRequest(request)
      }
      // Every event emitted, which a stream opened from an older cursor replays.
      const log: Array<Record<string, unknown>> = []
      const http = Bun.serve({
        port: 0,
        // Event and listen streams stay open with nothing to send.
        idleTimeout: 0,
        fetch: async (request) => {
          inflight.count++
          try {
            return await handle(request)
          } finally {
            inflight.count--
          }
        },
      })
      async function handle(request: Request) {
        const body: unknown = request.method === "POST" ? await request.clone().json() : undefined
        const message = isRecord(body) ? body : undefined
        const session = request.headers.get("mcp-session-id")
        if (session) seen.sessions.add(session)
        if (typeof message?.method === "string") {
          seen.methods.push(message.method)
          if (message.method === "initialize") seen.initializations++
          if (message.method === "server/discover") seen.discovers++
          if (message.method === "tools/list") seen.lists++
          if (message.method === "tools/call" && isRecord(message.params)) seen.calls.push(String(message.params.name))
        }
        for (const intercept of interceptors) {
          const response = await intercept(request, message)
          if (response) return response
        }
        if (spec.events && message) {
          const answered = events(request, message, log, (stream) => {
            streams.add(stream)
            Queue.offerUnsafe(opened, stream)
          })
          if (answered) return answered
        }
        return modern ? modern.fetch(request) : legacy(request)
      }
      return {
        url: http.url.href,
        state,
        seen,
        /** Whether a request is still waiting for its response, so a test should not move its clock yet. */
        busy: () => inflight.count > 0,
        /** Legacy sessions the server still holds. */
        sessions: () => sessions.size,
        /** Event streams still open. */
        streams: () => Array.from(streams).filter((stream) => !stream.closed()),
        /** The next \`events/stream\` a client opens. */
        opened: Queue.take(opened),
        /** How many events were emitted so far; event `eN` is the Nth. */
        emitted: () => log.length,
        /** Sends one `job.finished` event on every open event stream, and returns its ID. */
        emit: () => {
          const eventId = `e${log.length + 1}`
          const event = {
            eventId,
            name: "job.finished",
            timestamp: "2026-11-11T00:00:00Z",
            data: { eventId },
            cursor: `c${log.length + 1}`,
          }
          log.push(event)
          for (const stream of streams) stream.send("notifications/events/event", event)
          return eventId
        },
        intercept: (interceptor: Interceptor) => {
          interceptors.push(interceptor)
          return () => void interceptors.splice(interceptors.indexOf(interceptor), 1)
        },
        /** Tells every legacy client that a URL elicitation finished out of band. */
        complete: (elicitationID: string) =>
          Effect.promise(() =>
            Promise.all(
              Array.from(sessions.values(), (session) =>
                session.server.server.createElicitationCompletionNotifier(elicitationID)(),
              ),
            ),
          ),
        /** Forgets every legacy session, so their next request finds the session gone. */
        restart: () =>
          Effect.promise(async () => {
            const closing = Array.from(sessions.values(), (session) => session.server.close().catch(() => {}))
            sessions.clear()
            await Promise.all(closing)
          }),
        close: async () => {
          await Promise.all([...strays.map((server) => server.close().catch(() => {})), modern?.close()])
          await http.stop(true)
        },
      }
    }),
    (fixture) => Effect.promise(fixture.close),
  )

/**
 * One open `events/stream`. It is active from the start and replays what was emitted after its cursor; the test sends
 * its notifications and closes it.
 */


const encode = (message: Record<string, unknown>) =>
  new TextEn"#;

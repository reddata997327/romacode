//! Rust counterpart of the TypeScript module `romacode/packages/server/script/workerd-machine-link.worker.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context, Effect, Scope } from "effect"
//   import { ChildProcess } from "effect/process"
//   import type { DurableObjectStorage } from "@romacode/core/database/sqlite.workerd"
//   import { Environment } from "@romacode/core/environment/index"
//   import { Machines } from "@romacode/core/machine/machines"
//   import { ServerFetch } from "../src/fetch"
//   import { ServerWorkerd } from "../src/workerd"
//   import type { WorkerdMachineLink } from "../src/workerd-machine-link"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct Home {
}

impl Home {
    pub fn new(_private_readonly_state__State: String) -> Self {
        Default::default()
    }

    pub fn fetch(_request: Request) {
        // fetch(request: Request) {
        //     const machines = request.headers.get("x-machines") === "on"
        //     this.handler ??= Effect.runPromise(
        //       ServerWorkerd.create({
        //         storage: this.state.storage,
        //         app: { version: "workerd-machine-link" },
        //         password: "secret",
        //         config: { content: JSON.stringify({ experimental: { machines } }) },
        //       }).pipe(Scope.provide(Scope.makeUnsafe())),
        //     )
        //     return this.handler.then((handler) => handler(request))
    }
}
#[derive(Debug, Clone, Default)]
pub struct HibernatingHome {
}

impl HibernatingHome {
    pub fn boot() {
        // private boot() {
        //     const ctx = this.ctx
        //     const options = {
        //       storage: ctx.storage,
        //       state: {
        //         acceptWebSocket: (socket, tags) => ctx.acceptWebSocket(socket, tags),
        //         getWebSockets: (tag) => ctx.getWebSockets(tag),
        //       } satisfies WorkerdMachineLink.State,
        //       app: { version: "workerd-machine-link" },
        //       password: "secret",
        //       config: { content: JSON.stringify({ experimental: { machines: true } }) },
        //     }
        //     return Effect.runPromise(
        //       Effect.gen(function* () {
        //         const context = yield* ServerFetch.build(ServerWorkerd.routes(options))
        //         const handler = yield* ServerWorkerd.serve(context, options)
        //         return { handler, machines: Context.get(context, Machines.Service) }
        //       }).pipe(Scope.provide(Scope.makeUnsafe())),
        //     )
    }
    pub fn runPromise(_Effect_gen_function___: String) {
        // runPromise(
        //       Effect.gen(function* () {
        //         const context = yield* ServerFetch.build(ServerWorkerd.routes(options))
        //         const handler = yield* ServerWorkerd.serve(context, options)
        //         return { handler, machines: Context.get(context, Machines.Service) }
    }
    pub fn fetch(_request: Request) {
        // async fetch(request: Request) {
        //     const path = new URL(request.url).pathname
        //     if (path === "/__probe/wake") {
        //       this.wake = this.boot()
        //       await this.wake
        //       return new Response(null, { status: 204 })
        //     }
        //     if (path === "/__probe/abort") this.ctx.abort("probe")
        //     const wake = await this.wake
        //     const gpu = Environment.ID.make("gpu")
        //     if (path === "/__probe/spawn") {
        //       await Effect.runPromise(
        //         Effect.flatMap(wake.machines.get(gpu), (environment) =>
        //           environment.spawner.spawn(ChildProcess.make("sleep", ["100"], { cwd: "/home/worker" })),
        //         ).pipe(Scope.provide(this.work)),
        //       )
        //       return new Response(null, { status: 204 })
        //     }
        //     if (path !== "/__probe/roundtrip") return wake.handler(request)
        //     const bytes = crypto.getRandomValues(new Uint8Array(65_536))
        //     const read = await Effect.runPromise(
        //       Effect.gen(function* () {
        //         const files = (yield* wake.machines.get(gpu)).files
        //         // Larger than one frame each way.
        //         const large = new Uint8Array(200_000).map((_, index) => bytes[index % bytes.length])
        //         yield* files.write("/roundtrip", large)
        //         return (yield* files.read("/roundtrip")).bytes.every((byte, index) => byte === large[index])
        //       }),
        //     )
        //     return Response.json({ read })
    }
    pub fn runPromise(_Effect_gen_function___: String) {
        // runPromise(
        //       Effect.gen(function* () {
        //         const files = (yield* wake.machines.get(gpu)).files
        //         // Larger than one frame each way.
        //         const large = new Uint8Array(200_000).map((_, index) => bytes[index % bytes.length])
        //         yield* files.write("/roundtrip", large)
        //         return (yield* files.read("/roundtrip")).bytes.every((byte, index) => byte === large[index])
    }
    pub fn webSocketMessage(_socket: String /* WorkerdMachineLink.HibernatableSocket */, _message: String /* ArrayBuffer | string */) {
        // async webSocketMessage(socket: WorkerdMachineLink.HibernatableSocket, message: ArrayBuffer | string) {
        //     ;(await this.wake).handler.webSocketMessage(socket, message)
    }
    pub fn webSocketClose(_socket: String /* WorkerdMachineLink.HibernatableSocket */, _code: f64, _reason: String, _clean: bool) {
        // async webSocketClose(socket: WorkerdMachineLink.HibernatableSocket, code: number, reason: string, clean: boolean) {
        //     ;(await this.wake).handler.webSocketClose(socket, code, reason, clean)
    }
    pub fn webSocketError(_socket: String /* WorkerdMachineLink.HibernatableSocket */, _error: String) {
        // async webSocketError(socket: WorkerdMachineLink.HibernatableSocket, error: unknown) {
        //     ;(await this.wake).handler.webSocketError(socket, error)
    }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The Durable Objects script/workerd-machine-link.ts runs in Miniflare: `ServerWorkerd` behind a password, with machines
// on unless the request asks `?machines=off`, each in a Durable Object of its own, and `?home=hibernating` one that takes
// machine links with WebSocket Hibernation.








interface State {
  readonly storage: DurableObjectStorage
}

interface Namespace {
  idFromName(name: string): unknown
  get(id: unknown): { fetch(request: Request): Promise<Response> }
}



type Ctx = State & WorkerdMachineLink.State & { abort(reason?: string): void }

/**
 * A home whose machine links hibernate: `ctx` is passed as `state` and its WebSocket methods are forwarded. Routes
 * under `/__probe/` exist only for the probe. workerd evicts an idle object after ten seconds, but Romacode's server
 * holds Effect timers that keep it from ever being idle, so `wake` stands in: it forgets this wake's server without
 * closing anything, as hibernation does, and boots the next over the same storage and sockets through a fresh `ctx`, as
 * each wake has. `abort` resets the object as a crash or deploy does, which drops its sockets. `roundtrip` writes a
 * file on `gpu` and reads it back, which no HTTP route does, so frames cross the link both ways; `spawn` starts a
 * process on `gpu` and leaves it running.
 */


export default {
  fetch(request: Request, env: { readonly HOME: Namespace; readonly HIBERNATING: Namespace }) {
    const url = new URL(request.url)
    if (url.searchParams.get("home") === "hibernating")
      return env.HIBERNATING.get(env.HIBERNATING.idFromName("hibernating")).fetch(request)
    const machines = url.searchParams.get("machines") ?? "on"
    const forwarded = new Request(request, { headers: new Headers(request.headers) })
    forwarded.headers.set("x-machines", machines)
    return env.HOME.get(env.HOME.idFromName(machines)).fetch(forwarded)
  },
}"#;

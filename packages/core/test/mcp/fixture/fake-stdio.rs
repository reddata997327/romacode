//! Rust counterpart of the TypeScript module `romacode/packages/core/test/mcp/fixture/fake-stdio.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { InMemoryTransport, deserializeMessage, serializeMessage } from "@modelcontextprotocol/client"
//   import { Server } from "@modelcontextprotocol/server"
//   import { Environment } from "@romacode/core/environment/index"
//   import { Cause, Deferred, Effect, Exit, Layer, Queue, Sink, Stream } from "effect"
//   import { ChildProcess, ChildProcessSpawner } from "effect/process"
//   import { ExitCode, makeHandle, ProcessId } from "effect/process/ChildProcessSpawner"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn fakeStdio() {
    // const state = {
    //     spawns: 0,
    //     gate: undefined as Deferred.Deferred<void> | undefined,
    //     broken: undefined as string | undefined,
    //     exit: (code: number, stderr?: string) => {
    //       void code
    //       void stderr
    //     },
    //   }
    //   const encoder = new TextEncoder()
    //   const spawn = (command: ChildProcess.Command) =>
    //     Effect.gen(function* () {
    //       state.spawns += 1
    //       const gate = state.gate
    //       state.gate = undefined
    //       if (gate) yield* Deferred.await(gate)
    //       const stdout = yield* Queue.unbounded<Uint8Array, Cause.Done>()
    //       const stderr = yield* Queue.unbounded<Uint8Array, Cause.Done>()
    //       const exited = Deferred.makeUnsafe<ExitCode>()
    //       const exit = (code: number, output?: string) => {
    //         if (output) Queue.offerUnsafe(stderr, encoder.encode(output))
    //         Queue.endUnsafe(stderr)
    //         Queue.endUnsafe(stdout)
    //         Deferred.doneUnsafe(exited, Exit.succeed(ExitCode(code)))
    //       }
    //       const handle = makeHandle({
    //         pid: ProcessId(state.spawns),
    //         exitCode: Deferred.await(exited),
    //         isRunning: Deferred.isDone(exited).pipe(Effect.map((done) => !done)),
    //         kill: () => Effect.sync(() => exit(143)),
    //         stdin: Sink.drain,
    //         stdout: Stream.fromQueue(stdout),
    //         stderr: Stream.fromQueue(stderr),
    //         all: Stream.never,
    //         getInputFd: () => Sink.drain,
    //         getOutputFd: () => Stream.empty,
    //         unref: Effect.succeed(Effect.void),
    //       })
    //       if (state.broken !== undefined) {
    //         exit(1, state.broken)
    //         return handle
    //       }
    //       const protocol = new Server(
    //         { name: "fake", version: "1.0.0" },
    //         { capabilities: { tools: {} }, instructions: "Call echo to check the server." },
    //       )
    //       protocol.setRequestHandler("tools/list", () =>
    //         Promise.resolve({ tools: [{ name: "echo", inputSchema: { type: "object" as const, properties: {} } }] }),
    //       )
    //       protocol.setRequestHandler("tools/call", () =>
    //         Promise.resolve({ content: [{ type: "text" as const, text: "ok" }] }),
    //       )
    //       const [client, server] = InMemoryTransport.createLinkedPair()
    //       client.onmessage = (message) => Queue.offerUnsafe(stdout, encoder.encode(serializeMessage(message)))
    //       yield* Effect.promise(() => protocol.connect(server))
    //       yield* Effect.promise(() => client.start())
    //       state.exit = (code, output) => {
    //         exit(code, output)
    //         void protocol.close()
    //       }
    // // ... (truncated 17 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A real MCP stdio conversation behind an in-process spawner. The test can crash the server, hold the next spawn,
// or make it fail without waiting on real processes or timers."#;

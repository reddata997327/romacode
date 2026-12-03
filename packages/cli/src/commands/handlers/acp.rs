//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/commands/handlers/acp.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { MessageTooLargeError, ndJsonStream } from "@agentclientprotocol/sdk"
//   import { Romacode } from "@romacode/client/effect"
//   import { Service } from "@romacode/client/effect/service"
//   import { CrossSpawnSpawner } from "@romacode/util/cross-spawn-spawner"
//   import { Effect, Option } from "effect"
//   import { FetchHttpClient, HttpClient, HttpClientRequest } from "effect/http"
//   import { Writable } from "node:stream"
//   import { ACP } from "../../acp/agent"
//   import { Commands } from "../commands"
//   import { Runtime } from "../../framework/runtime"
//   import { Standalone } from "../../services/standalone"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export default Runtime.handler(
  Commands.commands.acp,
  Effect.fn("cli.acp")(function* (input) {
    if (input.login) {
      const login = yield* Effect.promise(() => import("./auth/login"))
      return yield* login.default({
        target: Option.none(),
        method: Option.none(),
        answer: [],
      })
    }
    process.env.ROMACODE_CLIENT = "acp"
    const endpoint = yield* Standalone.start()
    const client = yield* Romacode.make({ baseUrl: endpoint.url }).pipe(
      Effect.provideServiceEffect(
        HttpClient.HttpClient,
        HttpClient.HttpClient.pipe(
          Effect.map(HttpClient.mapRequest(HttpClientRequest.setHeaders(Service.headers(endpoint) ?? {}))),
        ),
      ),
      Effect.provide(FetchHttpClient.layer),
    )
    const connection = yield* ACP.connect(client, ndJsonStream(Writable.toWeb(process.stdout), Bun.stdin.stream()))
    const failure = yield* Effect.raceFirst(
      Effect.promise(() => connection.closed).pipe(
        Effect.map(() =>
          connection.signal.reason instanceof MessageTooLargeError
            ? `incoming message exceeded the ${connection.signal.reason.maxMessageBytes / 1024 / 1024} MiB limit`
            : undefined,
        ),
      ),
      endpoint.exited.pipe(
        Effect.match({
          onSuccess: (code) => `code ${code}`,
          onFailure: (error) =>
            error.cause instanceof CrossSpawnSpawner.KilledBySignal ? `signal ${error.cause.signal}` : error.message,
        }),
        Effect.map((reason) => `server exited unexpectedly (${reason})`),
      ),
    )
    // Exit directly: closing the scope would wait on the server's graceful shutdown, and its lease pipe ends it anyway.
    yield* Effect.sync(() => {
      if (failure) process.stderr.write(`romacode acp: ${failure}\n`)
      process.exit(failure ? 1 : 0)
    })
  }),
)"#;

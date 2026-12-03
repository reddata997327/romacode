//! Rust counterpart of the TypeScript module `romacode/packages/http-recorder/test/support.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { NodeFileSystem } from "@effect/platform-node-shared"
//   import { Cause, Effect, Exit } from "effect"
//   import { HttpBody, HttpClient, HttpClientRequest } from "effect/http"
//   import { mkdtempSync, readFileSync, rmSync } from "node:fs"
//   import { tmpdir } from "node:os"
//   import { join } from "node:path"
//   import { decodeCassette, type Interaction } from "../src/cassette/model"
//   import { Service, fileSystem } from "../src/cassette/store"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const tempDirectory_SOURCE: &str = r#"(prefix: string) => {
  const directory = mkdtempSync(join(tmpdir(), prefix))
  return {
    path: directory,
    [Symbol.dispose]() {
      rmSync(directory, { recursive: true, force: true })
    },
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const post_SOURCE: &str = r#"(url: string, body: object) =>
  Effect.gen(function* () {
    const http = yield* HttpClient.HttpClient
    const response = yield* http.execute(
      HttpClientRequest.post(url, {
        headers: { "content-type": "application/json" },
        body: HttpBody.text(JSON.stringify(body), "application/json"),
      }),
    )
    return yield* response.text
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const readCassette_SOURCE: &str = r#"(file: string) => decodeCassette(JSON.parse(readFileSync(file, "utf8")))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const runFileCassette_SOURCE: &str = r#"<A, E>(directory: string, effect: Effect.Effect<A, E, Service>) =>
  Effect.runPromise(effect.pipe(Effect.provide(fileSystem({ directory })), Effect.provide(NodeFileSystem.layer)))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const seedCassetteDirectory_SOURCE: &str = r#"(directory: string, name: string, interactions: ReadonlyArray<Interaction>) =>
  runFileCassette(
    directory,
    Effect.gen(function* () {
      const cassette = yield* Service
      yield* Effect.forEach(interactions, (interaction) => cassette.append(name, interaction))
    }),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const withEnvironment_SOURCE: &str = r#"async <A>(name: string, value: string | undefined, run: () => Promise<A>) => {
  const previous = process.env[name]
  if (value === undefined) delete process.env[name]
  else process.env[name] = value
  try {
    return await run()
  } finally {
    if (previous === undefined) delete process.env[name]
    else process.env[name] = previous
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const failureText_SOURCE: &str = r#"(exit: Exit.Exit<unknown, unknown>) => {
  if (Exit.isSuccess(exit)) return ""
  return Cause.prettyErrors(exit.cause).join("\n")
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

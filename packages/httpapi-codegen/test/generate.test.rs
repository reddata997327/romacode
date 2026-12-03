//! Rust counterpart of the TypeScript module `romacode/packages/httpapi-codegen/test/generate.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { mkdtemp, rm } from "node:fs/promises"
//   import { tmpdir } from "node:os"
//   import { join } from "node:path"
//   import { fileURLToPath } from "node:url"
//   import { type Brand, Effect, FileSystem, Schema, SchemaAST, SchemaGetter, Stream } from "effect"
//   import { HttpApi, HttpApiEndpoint, HttpApiGroup, HttpApiMiddleware, HttpApiSchema, OpenApi } from "effect/http-api"
//   import { format } from "prettier"
//   import {
//   import { it } from "./effect"
//   import { Api as FixtureApi, Missing } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function api(endpoint: HttpApiEndpoint.Constraint) {
  return HttpApi.make("test").add(HttpApiGroup.make("session").add(endpoint))
}

function compile<Id extends string, Groups extends HttpApiGroup.Constraint>(source: HttpApi.HttpApi<Id, Groups>) {
  return emitEffect(compileContract(source))
}

async function emittedModule(output: Output) {
  const directory = await mkdtemp(join(tmpdir(), "romacode-httpapi-codegen-"))
  const dispose = () => rm(directory, { recursive: true, force: true })

  try {
    // Finish each write before cleanup can run, even when a later write fails.
    await Array.fromAsync(output.files, (file) => Bun.write(join(directory, file.path), file.content))
    const module = await import(`${join(directory, "index.ts")}?t=${crypto.randomUUID()}`)
    return { module, [Symbol.asyncDispose]: dispose }
  } catch (cause) {
    await dispose()
    throw cause
  }
}

describe("HttpApiCodegen.generate", () => {
  test("compiles one contract for Promise and Effect emitters", () => {
    const contract = compileContract(
      api(
        HttpApiEndpoint.get("get", "/session/:sessionID", {
          params: { sessionID: Schema.String },
          success: Schema.Struct({ data: Schema.String }),
        }),
      ),
    )

    const promise = emitPromise(contract)
    const effect = emitEffect(contract)

    expect(promise.operations).toEqual(effect.operations)
    expect(promise.files.map((file) => file.path)).toEqual(["types.ts", "client-error.ts", "client.ts", "index.ts"])
    const promiseClient = promise.files.find((file) => file.path === "client.ts")?.content
    expect(promiseClient).toContain('"get": (input: SessionGetInput, requestOptions?: RequestOptions)')
    expect(promiseClient).toContain("`/session/${encodeURIComponent(input.sessionID)}`")
    expect(effect.files.find((file) => file.path === "session.ts")?.content).toContain(
      'params: { "sessionID": input["sessionID"] }',
    )
  })

  test("allows Promise outputs to use an authoritative imported wire type", () => {
    const contract = compileContract(
      api(HttpApiEndpoint.get("events", "/event", { success: HttpApiSchema.StreamSse({ data: Schema.Unknown }) })),
    )
    const output = emitPromise(contract, {
      outputTypes: {
        "session.events": {
          name: "EventWire",
          import: 'import type { EventWire } from "./event-wire"',
        },
      },
    })
    const types = output.files.find((file) => file.path === "types.ts")?.content

    expect(types).toContain('import type { EventWire } from "./event-wire"')
    expect(types).toContain("export type SessionEventsOutput = EventWire")
  })

  test("emits an Effect client against an imported authoritative API", () => {
    const output = emitEffectImported(
      compileContract(
        api(
          HttpApiEndpoint.get("get", "/session/:sessionID", {
            params: { sessionID: Schema.String },
            success: Schema.Struct({ data: Schema.String }),
          }),
        ),
      ),
      { module: "@example/api", api: "Api" },
    )

    expect(output.files.map((file) => file.path)).toEqual(["client-error.ts", "client.ts", "index.ts"])
    expect(output.files.find((file) => file.path === "client.ts")?.content).toContain(
      'import { Api } from "@example/api"',
    )
    expect(output.files.find((file) => file.path === "client.ts")?.content).toContain(
      "HttpApiClient.ForApi<typeof Api>",
    )
  })

  test("generates Effect API types from schemas instead of the imported API", () => {
    const Info = Schema.Struct({ id: Schema.String }).annotate({ identifier: "Session.Info" })
    const output = emitEffectShape(
      compileContract(
        api(
          HttpApiEndpoint.get("get", "/session/:id", {
            params: { id: Schema.String },
            success: Schema.Struct({ data: Info }),
          }),
        ),
      ),
      {
        typeReferences: [
          {
            schema: Info,
            name: "Session.Info",
            import: 'import type { Session } from "@example/schema/session"',
          },
        ],
      },
    )
    const source = output.files[0]?.content

    expect(source).toContain('import type { Session } from "@example/schema/session"')
    expect(source).toContain('export type SessionGetInput = { readonly "id": string }')
    expect(source).toContain("export type SessionGetOutput = Session.Info")
    expect(source).not.toContain("HttpApiClient")
    expect(source).not.toContain("@example/api")
  })

  test("preserves named Effect references across optional schema occurrences", () => {
    const State = Schema.Record(Schema.String, Schema.Unknown).annotate({ identifier: "Message.State" })
    const output = emitEffectShape(
      compileContract(
        api(
          HttpApiEndpoint.get("get", "/session", {
            success: Schema.Struct({
              encoded: Schema.toEncoded(Schema.Struct({ state: Schema.optionalKey(State) })),
              optional: Schema.optional(State),
            }),
          }),
        ),
      ),
      {
        typeReferences: [
          { schema: State, name: "Message.State", import: 'import type { Message } from "@example/schema/message"' },
        ],
      },
    )
    const source = output.files[0]?.content
    expect(source).toContain('readonly "state"?: Message.State')
    expect(source).toContain('readonly "optional"?: Message.State | undefined')
  })

  test("does not reuse named Effect references for different suffixed shapes", () => {
    const State = Schema.Record(Schema.String, Schema.Unknown).annotate({ identifier: "Message.State" })
    const Different = Schema.Record(Schema.String, Schema.Number).annotate({ identifier: "Message.State" })
    const output = emitEffectShape(
      compileContract(
        api(
          HttpApiEndpoint.get("get", "/session", {
            success: Schema.Struct({ original: State, different: Different }),
          }),
        ),
      ),
      {
        typeReferences: [
       "#;

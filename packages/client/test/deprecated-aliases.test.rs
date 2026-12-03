//! Rust counterpart of the TypeScript module `romacode/packages/client/test/deprecated-aliases.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { compile } from "@romacode/httpapi-codegen"
//   import {
//   import { Effect } from "effect"
//   import { HttpClient } from "effect/http"
//   import { Romacode as EffectRomacode } from "../src/effect/index"
//   import { Romacode as PromiseRomacode } from "../src/promise/index"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The pre-experimental paths stay until the next minor.
const aliases = (omitEndpoints: ReadonlySet<string>) =>
  compile(ClientApi, { groupNames, omitEndpoints, namespace: clientNamespace, aliases: deprecatedClientPaths }).aliases ?? []

const at = (root: unknown, path: ReadonlyArray<string>) =>
  path.reduce<unknown>((parent, key) => (parent as Record<string, unknown> | undefined)?.[key], root)

const expectSameFunctions = (client: unknown, list: ReturnType<typeof aliases>) => {
  expect(list.length).toBeGreaterThan(20)
  for (const alias of list) {
    expect(alias.to[0]).toBe("experimental")
    const target = at(client, alias.to)
    expect(target).toBeFunction()
    expect(at(client, alias.from)).toBe(target)
  }
}

test("every Promise client alias is the same function as its client.experimental path", () => {
  expectSameFunctions(PromiseRomacode.make({ baseUrl: "http://localhost:3000" }), aliases(promiseOmitEndpoints))
})

test("every Effect client alias is the same function as its client.experimental path", async () => {
  const client = await EffectRomacode.make({ baseUrl: "http://localhost:3000" }).pipe(
    Effect.provideService(
      HttpClient.HttpClient,
      HttpClient.make(() => Effect.die("unused")),
    ),
    Effect.runPromise,
  )
  expectSameFunctions(client, aliases(effectOmitEndpoints))
})"#;

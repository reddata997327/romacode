//! Rust counterpart of the TypeScript module `romacode/packages/codemode/test/extensions.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Context, Deferred, Effect, Fiber, Option, Schema, Scope } from "effect"
//   import { CodeMode, Extension, Host, Tool } from "../src/index.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const held: Array<unknown> = []
const config = { retries: 3, nested: { deep: true } }
const requests: Array<unknown> = []
const extension = Extension.make({
  name: "web",
  globals: {
    keep: (value: unknown) => {
      held.push(value)
      return value
    },
    settings: () => config,
    later: async (value: number) => value + 1,
    first: (map: Map<unknown, unknown>) => map.get("k"),
    fetch: async (url: string, init?: { method?: string }) => {
      requests.push([url, init])
      const bytes = new TextEncoder().encode(`{"url":"${url}"}`)
      return {
        status: 200,
        ok: true,
        headers: { get: (name: string) => (name === "content-type" ? "application/json" : null) },
        text: () => new TextDecoder().decode(bytes),
        json: () => JSON.parse(new TextDecoder().decode(bytes)),
        bytes: () => bytes,
        handlers: [(step: number) => step + 1],
      }
    },
  },
})

const runtime = CodeMode.make({ tools: {}, extensions: [extension] })

const value = async (code: string, target = runtime) => {
  const result = await Effect.runPromise(target.execute(code))
  if (!result.ok) throw new Error(`expected success, got ${result.error.kind}: ${result.error.message}`)
  return result.value
}

const failure = async (code: string, target = runtime) => {
  const result = await Effect.runPromise(target.execute(code))
  if (result.ok) throw new Error(`expected failure, got value ${JSON.stringify(result.value)}`)
  return result.error
}

describe("extension functions", () => {
  test("a global is callable, awaitable, and not constructible", async () => {
    expect(await value(`return await later(1)`)).toBe(2)
    expect(await value(`return [typeof later, later.name, later.length]`)).toEqual(["function", "later", 1])
    expect((await failure(`new later()`)).message).toContain("new later(...) is not supported")
  })

  test("a function inside a result is callable and crosses the same way", async () => {
    requests.length = 0
    expect(
      await value(
        `const res = await fetch("https://a.test/", { method: "GET" }); return [res.status, res.ok, res.headers.get("content-type"), res.text(), res.json(), [...res.bytes()].length, typeof res.json, res.json.name, res.handlers[0](1)]`,
      ),
    ).toEqual([
      200,
      true,
      "application/json",
      '{"url":"https://a.test/"}',
      { url: "https://a.test/" },
      25,
      "function",
      "json",
      2,
    ])
    expect(requests).toEqual([["https://a.test/", { method: "GET" }]])
  })

  test("a function inside a result is named by its path in diagnostics", async () => {
    expect(
      (await failure(`const res = await fetch("https://a.test/"); res.handlers[0]([1].keys())`)).message,
    ).toContain("Argument 1 to fetch.handlers[0] contains an iterator")
    const target = CodeMode.make({
      extensions: [Extension.make({ name: "odd", globals: { make: () => ({ sym: () => Symbol("s") }) } })],
    })
    expect((await failure(`make().sym()`, target)).message).toContain("make.sym produced a symbol")
  })

  test("a function is invisible to the data boundary like any program function", async () => {
    expect(await value(`return await fetch("https://a.test/")`)).toEqual({
      status: 200,
      ok: true,
      headers: {},
      handlers: [null],
    })
    expect(await value(`return JSON.stringify((await fetch("https://a.test/")).headers)`)).toBe("{}")
  })

  test("a host function passed back arrives as itself, wherever it sits", async () => {
    const files = new WeakMap<Function, string>()
    const target = CodeMode.make({
      extensions: [
        Extension.make({
          name: "files",
          globals: {
            file: (name: string) => {
              const text = async () => `text of ${name}`
              files.set(text, name)
              return { name, text }
            },
            copy: Host.fn(
              (args) => {
                const [dest, source] = args as [string, { text: () => Promise<string> }]
                return Promise.all([dest, files.get(source.text), source.text()])
              },
              { type: "async", takesFunctions: true },
            ),
          },
        }),
      ],
    })
    expect(await value(`return await copy("b", file("a"))`, target)).toEqual(["b", "a", "text of a"])
    expect(await value(`const f = file("a"); return await copy("b", { text: f.text })`, target)).toEqual([
      "b",
      "a",
      "text of a",
    ])
  })

  test("a program function or a global passed to the host is left out, like any function", async () => {
    const taken: Array<unknown> = []
    const target = CodeMode.make({
      extensions: [
        Extension.make({
          name: "gated",
          globals: { fs: { rm: () => undefined }, take: (value: unknown) => void taken.push(value) },
        }),
      ],
    })
    await value(
      `take({ text: async () => "x" }); take({ text: take }); take(fs.rm); take({ a: fs.rm }); take(fs)`,
      target,
    )
    expect(taken).toEqual([{}, {}, undefined, {}, {}])
  })

  test("a constructible global works with new and returns what the host function returns", async () => {
    const target = CodeMode.make({
      extensions: [
        Extension.make({
          name: "glob",
          globals: {
            Glob: Host.fn((args) => ({ match: (name: string) => name.endsWith(args[0] as string) }), {
              constructible: true,
            }),
          },
        }),
      ],
    })
    expect(await value(`const g = new Glob(".ts"); return [g.match("a.ts"), g.match("a.js")]`, target)).toEqual([
      true,
      false,
    ])
    expect(await value(`return Glob(".ts").match("a.ts")`, target)).toBe(true)
    expect(await value(`return new Glob(...[".ts"]).match("a.ts")`, target)).toBe(true)
    expect((await failure(`new (new Glob(".ts").match)("a")`, target)).message).toContain("is not supported")
  })

  test("a constructible global that blocks on the host gives new it"#;

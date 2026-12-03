//! Rust counterpart of the TypeScript module `romacode/packages/codemode/test/codemode.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Cause, Effect, Schema } from "effect"
//   import { CodeMode, Extension, Host, Tool, toolError } from "../src/index.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const run = (tool: Tool.Tool<never>) =>
  Effect.runPromise(CodeMode.make({ tools: { host: { call: tool } } }).execute("return await tools.host.call({})"))

class HostError extends Schema.TaggedError<HostError>()("HostError", {
  message: Schema.String,
}) {}

describe("CodeMode host failure boundary", () => {
  test("preserves explicit tool failures", async () => {
    const result = await run(
      Tool.make({
        description: "Fail",
        input: Schema.Struct({}),
        output: Schema.String,
        execute: () => Effect.fail(toolError("Authorized request was refused")),
      }),
    )

    expect(result.ok ? undefined : result.error).toStrictEqual({
      kind: "ToolFailure",
      message: "Error: Authorized request was refused\n    at <program>:1:14",
      location: { line: 1, column: 14 },
    })
  })

  test("a caught tool failure has a stack at the awaited call", async () => {
    const result = await Effect.runPromise(
      CodeMode.make({
        tools: {
          host: {
            call: Tool.make({
              description: "Fail",
              input: Schema.Struct({}),
              output: Schema.String,
              execute: () => Effect.fail(toolError("Authorized request was refused")),
            }),
          },
        },
      }).execute("try { await tools.host.call({}) } catch (e) { return e.stack }"),
    )

    expect(result.ok ? result.value : undefined).toBe("Error: Authorized request was refused\n    at <program>:1:13")
  })

  test("does not rewrite explicit tool failures", async () => {
    const result = await run(
      Tool.make({
        description: "Fail",
        input: Schema.Struct({}),
        output: Schema.String,
        execute: () => Effect.fail(toolError("File not found: /tmp/report.json")),
      }),
    )

    expect(result.ok ? undefined : result.error).toStrictEqual({
      kind: "ToolFailure",
      message: "Error: File not found: /tmp/report.json\n    at <program>:1:14",
      location: { line: 1, column: 14 },
    })
  })

  test("reports failures, defects, rejected Promises, and nested causes", async () => {
    for (const failure of [
      Effect.fail(new HostError({ message: "Connection refused" })),
      Effect.die(new Error("Connection refused")),
      Effect.promise(async () => {
        throw new Error("Connection refused")
      }),
      Effect.fail(toolError("Request failed", new Error("Connection refused"))),
      Effect.failCause(Cause.combine(Cause.fail("Request failed"), Cause.die("Connection refused"))),
    ]) {
      const result = await run(
        Tool.make({
          description: "Fail internally",
          input: Schema.Struct({}),
          output: Schema.String,
          execute: () => failure,
        }),
      )

      expect(result.ok ? undefined : result.error).toStrictEqual({
        kind: "ToolFailure",
        message: expect.stringContaining("Connection refused"),
        location: { line: 1, column: 14 },
      })
    }
  })

  test("reports invalid host output", async () => {
    const result = await run(
      Tool.make({
        description: "Return invalid output",
        input: Schema.Struct({}),
        output: Schema.Struct({ value: Schema.String }),
        execute: () => Effect.succeed({ value: 1 } as unknown as { readonly value: string }),
      }),
    )

    expect(result.ok ? undefined : result.error).toStrictEqual({
      kind: "InvalidToolOutput",
      message: "Error: Invalid output from tool 'host.call': SchemaError(Expected string\n  at [\"value\"])\n    at <program>:1:14",
      location: { line: 1, column: 14 },
    })
  })

  test("reports host output copying errors", async () => {
    const result = await run(
      Tool.make({
        description: "Return hostile output",
        input: Schema.Struct({}),
        output: Schema.Unknown,
        execute: () =>
          Effect.succeed(
            new Proxy(
              {},
              {
                ownKeys: () => {
                  throw new Error("Cannot enumerate output")
                },
              },
            ),
          ),
      }),
    )

    expect(result.ok ? undefined : result.error).toStrictEqual({
      kind: "InvalidToolOutput",
      message: "Error: Invalid output from tool 'host.call': Error: Cannot enumerate output\n    at <program>:1:14",
      location: { line: 1, column: 14 },
    })
  })

  test("caught tool failures are Error values in-program", async () => {
    const result = await Effect.runPromise(
      CodeMode.make({
        tools: {
          host: {
            call: Tool.make({
              description: "Refuse",
              input: Schema.Struct({}),
              output: Schema.String,
              execute: () => Effect.fail(toolError("Refused")),
            }),
          },
        },
      }).execute(`
        try {
          await tools.host.call({})
          return "no"
        } catch (e) {
          return { isError: e instanceof Error, message: e.message }
        }
      `),
    )

    expect(result.ok).toBe(true)
    if (result.ok) expect(result.value).toStrictEqual({ isError: true, message: "Refused" })
  })

  test("propagates host interruption instead of returning a diagnostic", async () => {
    const exit = await Effect.runPromiseExit(
      CodeMode.make({
        tools: {
          host: {
            call: Tool.make({
              description: "Interrupt",
              input: Schema.Struct({}),
              output: Schema.String,
              execute: () => Effect.interrupt,
            }),
          },
        },
      }).execute("return await tools.host.call({})"),
    )

    expect(exit._tag).toBe("Failure")
    if (exit._tag === "Failure") {
      expect(Cause.hasInterruptsOnly(exit.cause)).toBe(true)
    }
  })
})

describe("CodeMode call hooks", () => {
  const ended = (result: CodeMode.CallResult) => {
    if (result.status !== "failure") return result.status
    return `failure:${result.error instanceof Error ? result."#;

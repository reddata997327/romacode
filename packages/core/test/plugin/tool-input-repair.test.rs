//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/tool-input-repair.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Agent } from "@romacode/core/agent"
//   import { ToolInputRepairPlugin } from "@romacode/core/plugin/tool-input-repair"
//   import { Session } from "@romacode/core/session"
//   import { SessionMessage } from "@romacode/core/session/message"
//   import type { ToolHooks } from "@romacode/plugin/effect/tool"
//   import { Tool } from "@romacode/schema/tool"
//   import { Effect, type JsonSchema } from "effect"
//   import { it } from "../lib/effect"
//   import { host } from "./host"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function run(input: unknown, inputSchema: JsonSchema.JsonSchema) {
  const tool = {
    id: "test",
    name: "test",
    description: "Test repair",
    input: inputSchema,
    execute: () => Effect.succeed({ content: "unused" }),
  }
  const event: ToolHooks["execute.before"] = {
    tool: "test",
    info: tool,
    codemode: false,
    input,
    sessionID: Session.ID.make("ses_repair"),
    agent: Agent.ID.make("build"),
    messageID: SessionMessage.ID.make("msg_repair"),
    id: Tool.CallID.make("call_repair"),
  }
  const events: ToolHooks = {
    "execute.before": event,
    "execute.after": { ...event, status: "error", error: new Tool.Error({ message: "unused" }) },
  }
  const base = host()
  return ToolInputRepairPlugin.Plugin.effect(
    host({
      tool: {
        ...base.tool,
        list: () => Effect.succeed([tool]),
        hook: (name, callback) => callback(events[name]).pipe(Effect.orDie, Effect.as({ dispose: Effect.void })),
      },
    }),
  ).pipe(Effect.as(event))
}

const object = (properties: Record<string, unknown>, required?: string[]) => ({
  type: "object" as const,
  properties,
  ...(required ? { required } : {}),
})

describe("tool input repair plugin", () => {
  it.effect("preserves valid input identity, nested containers, and unknown properties", () =>
    Effect.gen(function* () {
      const nested = { enabled: true }
      const items = [2, 3]
      const input = { count: 2, nested, items, extra: "keep" }
      const event = yield* run(
        input,
        object({
          count: { type: "integer" },
          nested: object({ enabled: { type: "boolean" } }),
          items: { type: "array", items: { type: "number" } },
        }),
      )

      expect(event.input).toBe(input)
      expect((event.input as typeof input).nested).toBe(nested)
      expect((event.input as typeof input).items).toBe(items)
    }),
  )

  it.effect("parses root objects and repairs nested stringified containers", () =>
    Effect.gen(function* () {
      const schema = object({
        count: { type: "integer" },
        item: object({ enabled: { type: "boolean" } }),
        list: { type: "array", items: { type: "integer" } },
      })

      expect(
        (yield* run('{"count":"2","item":"{\\"enabled\\":\\"false\\"}","list":"[\\"3\\"]"}', schema)).input,
      ).toEqual({
        count: 2,
        item: { enabled: false },
        list: [3],
      })
      expect((yield* run("{broken", schema)).input).toBe("{broken")
      expect((yield* run("[]", schema)).input).toBe("[]")
      expect((yield* run(null, schema)).input).toBeNull()
    }),
  )

  it.effect("removes extras only from explicitly closed objects without mutating inputs", () =>
    Effect.gen(function* () {
      const input = {
        known: "2",
        extra: true,
        closed: { keep: "3", extra: true },
        open: { keep: "4", extra: true },
        items: [{ keep: "5", extra: true }],
      }
      const event = yield* run(input, {
        ...object({
          known: { type: "integer" },
          closed: { ...object({ keep: { type: "integer" } }), additionalProperties: false },
          open: object({ keep: { type: "integer" } }),
          items: {
            type: "array",
            items: { ...object({ keep: { type: "integer" } }), additionalProperties: false },
          },
        }),
        additionalProperties: false,
      })

      expect(event.input).toEqual({
        known: 2,
        closed: { keep: 3 },
        open: { keep: 4, extra: true },
        items: [{ keep: 5 }],
      })
      expect(input.extra).toBeTrue()
      expect(input.closed.extra).toBeTrue()
      expect(input.items[0]?.extra).toBeTrue()
      expect((yield* run({ extra: true }, { ...object({}), additionalProperties: false })).input).toEqual({})
    }),
  )

  it.effect("preserves unknown keys when patterned ownership cannot be determined", () =>
    Effect.gen(function* () {
      const input = { known: 1, match: "2", extra: true }
      const event = yield* run(input, {
        ...object({ known: { type: "integer" } }),
        additionalProperties: false,
        patternProperties: { "^match$": { type: "integer" } },
      })

      expect(event.input).toBe(input)
      expect((event.input as typeof input).match).toBe("2")
      expect((event.input as typeof input).extra).toBeTrue()
    }),
  )

  it.effect("preserves properties that may belong to composed object schemas", () =>
    Effect.gen(function* () {
      const input = { name: "example", extra: true }

      for (const keyword of ["allOf", "anyOf", "oneOf"]) {
        const event = yield* run(input, {
          type: "object",
          [keyword]: [object({ name: { type: "string" } })],
          additionalProperties: false,
        })

        expect(event.input).toBe(input)
      }
    }),
  )

  it.effect("removes only optional nonnullable nulls and non-object empty placeholders", () =>
    Effect.gen(function* () {
      const input = {
        optional: null,
        required: null,
        nullable: null,
        union: null,
        constant: null,
        permissive: null,
        referenced: null,
        placeholder: {},
        array: {},
        requiredPlaceholder: {},
        object: {},
        unknown: null,
      }
      const event = yield* run(
        input,
        object(
          {
            optional: { type: "string" },
            required: { type: "string" },
            nullable: { type: "string", nullable: true },
            union: { anyOf: [{ type: "integer" }, { type: "null" }] },
            constant: { anyOf: [{ type: "integer" }, { const: null }] },
            permissive: { anyOf: [{ type: "integer" }, true] },
            referenced: { anyOf: [{ type: "integer" }, { $ref: "#/$defs/nullable" }] },
            placeholder: { type: "integer" },
            array: { type: "array", items: { type: "string" } },
            requiredPlaceholder: { type: "boolean" },
            object: { type: "object" },
  "#;

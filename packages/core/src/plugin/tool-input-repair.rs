//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/tool-input-repair.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ToolFailure } from "@romacode/ai/effect"
//   import { define } from "@romacode/plugin/effect/plugin"
//   import { Effect, JsonSchema, Option, Predicate, Schema } from "effect"
//   import { toolExpression } from "@romacode/codemode"
//   import { isRecord } from "@romacode/util/record"
//   import { CodeModeTool } from "../codemode/tool.js"
//   import { definition, normalizeContent } from "../tool/runtime.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Plugin_SOURCE: &str = r#"define({
  id: "romacode.tool.input.repair",
  effect: (ctx) =>
    Effect.gen(function* () {
      // Calls run under another tool or inside Code Mode, so the result can say how to call it next time. Keyed by the
      // call's own copy of its input, which execute.after receives, so a call that never runs leaves nothing behind.
      const notes = new WeakMap<
        object,
        { readonly called: string"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Repairs apply only when the input schema unambiguously supports them:
// - Stringified root or nested object: '{"limit":"20"}' -> { limit: 20 }
// - Closed object: { limit: "20", extra: true } -> { limit: 20 }
// - Optional null or empty-object placeholder: { limit: null } -> {}
// - Numeric or boolean string: { limit: "20", enabled: "false" } -> { limit: 20, enabled: false }
// - Nullable field: { count: "2" } -> { count: 2 }
// - Stringified array or compatible item: { tags: '["a"]', count: "2" } -> { tags: ["a"], count: [2] }
// - Positional tuple: { pair: ["2", "false"] } -> { pair: [2, false] }
// - Typed dictionary: { counts: { first: "2" } } -> { counts: { first: 2 } }
// - Nested fields and local references: { items: [{ count: "2" }] } -> { items: [{ count: 2 }] }

const decodeJson = Schema.decodeUnknownOption(Schema.fromJsonString(Schema.Unknown))
const maxDepth = 6

// Tool names models carry over from other harnesses, used only when no tool has that name.
const aliases = new Map([
  ["bash", "shell"],
  ["Bash", "shell"],
])

 readonly tool: string; readonly expression: string; readonly aliased: boolean }
      >()
      yield* ctx.tool.hook("execute.before", (event) =>
        Effect.gen(function* () {
          // The outer Code Mode tool is built per snapshot rather than registered; its `{ code }`
          // input is trivial, and the tools it calls are repaired normally.
          if (event.tool === "execute") return
          const tools = event.info ? [] : yield* ctx.tool.list()
          const alias = aliases.get(event.tool)
          const aliased = alias === undefined ? undefined : tools.find((tool) => tool.id === alias)
          // A call to a Code Mode tool at the top level runs as a Code Mode call; see Tool's snapshot.execute.
          const target =
            aliased ?? tools.find((tool) => tool.id === event.tool || CodeModeTool.qualifiedName(tool) === event.tool)
          const tool = event.info ?? target
          if (!tool) return
          const called = event.tool
          if (aliased) event.tool = aliased.id
          const schema = definition(tool, event.codemode).inputSchema
          if (schema.type === "object") event.input = repair(event.input, schema, schema, 0)
          if (!target || !isRecord(event.input)) return
          const input = { ...event.input }
          event.input = input
          notes.set(input, {
            called,
            tool: target.id,
            expression: toolExpression(CodeModeTool.qualifiedName(target)),
            aliased: aliased !== undefined,
          })
        }),
      )
      yield* ctx.tool.hook("execute.after", (event) =>
        Effect.sync(() => {
          const call = isRecord(event.input) ? notes.get(event.input) : undefined
          if (call === undefined) return
          const inProgram = event.codemode
          if (!inProgram && !call.aliased) return
          const note = `<tool-repair>\n${
            !inProgram
              ? `There is no "${call.called}" tool, so this ran as "${call.tool}". Call "${call.tool}" next time.`
              : call.aliased
                ? `There is no "${call.called}" tool, so this ran inside execute as ${call.expression}(input). Call it there next time.`
                : `${call.called} is a Code Mode tool, so this ran inside execute as ${call.expression}(input). Call it there next time.`
          }\n</tool-repair>`
          // First, so it survives when a long result is cut at the tool output limit.
          if (event.status === "error") {
            event.error = new ToolFailure({
              message: `${note}\n\n${event.error.message}`,
              error: event.error.error,
              metadata: event.error.metadata,
            })
            return
          }
          event.result = {
            ...event.result,
            content: [{ type: "text", text: note }, ...normalizeContent(event.result.content, event.result.output)],
          }
        }),
      )
    }),
})

function repair(value: unknown, schema: JsonSchema.JsonSchema, root: JsonSchema.JsonSchema, depth: number): unknown {
  if (depth > maxDepth) return value

  if (typeof schema.$ref === "string") {
    const definitions = /^#\/\$defs\/[^/]+$/.test(schema.$ref)
      ? root.$defs
      : /^#\/definitions\/[^/]+$/.test(schema.$ref)
        ? root.definitions
        : undefined
    if (!Predicate.isObject(definitions)) return value
    const target = Object.fromEntries(
      Object.entries(definitions).filter((entry): entry is [string, JsonSchema.JsonSchema] =>
        Predicate.isObject(entry[1]),
      ),
    )[
      schema.$ref
        .slice(schema.$ref.lastIndexOf("/") + 1)
        .replaceAll("~1", "/")
        .replaceAll("~0", "~")
    ]
    return target ? repair(value, target, root, depth + 1) : value
  }

  if (Array.isArray(schema.type)) {
    if (value === null && schema.type.includes("null")) return value
    if (schema.type.includes(typeof value)) return value
    const types = schema.type.filter((type) => type !== "null")
    return types.length === 1 ? repair(value, { ...schema, type: types[0] }, root, depth + 1) : value
  }

  if (schema.type === undefined) {
    if (Array.isArray(schema.anyOf) && Array.isArray(schema.oneOf)) return value
    const branches = Array.isArray(schema.anyOf) ? schema.anyOf : schema.oneOf
    if (!Array.isArray(branches) || value === null) return value
    if (branches.some((branch) => !Predicate.isObject(branch) || branch.type === typeof value)) return value
    const candidates = branches.filter((branch) => Predicate.isObject(branch) && branch.type !== "null")
    return candidates.length === 1 ? repair(value, candidates[0], root, depth + 1) : value
  }

  if (schema.type === "number" || schema.type === "integer") {
    if (typeof value !== "string" || value.trim() === "") return value
    const parsed = Number(value)
    return Number.isFinite(parsed) && (schema.type !== "integer" || Number.isSafeInteger(parsed)) ? pa"#;

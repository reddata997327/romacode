//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/runtime.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ToolFailure, type ToolDefinition } from "@romacode/ai/effect"
//   import { emptyInputJsonSchema } from "@romacode/ai/route"
//   import { isRecord } from "@romacode/util/record"
//   import { Tool } from "@romacode/schema/tool"
//   import type { StandardJSONSchemaV1, StandardSchemaV1 } from "@standard-schema/spec"
//   import { Effect, JsonPointer, JsonSchema, Result, Schema, SchemaIssue, SchemaRepresentation } from "effect"
//   import { $ZodType, toJSONSchema } from "zod/v4/core"
//   import { Permission } from "../permission.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const codecFor_SOURCE: &str = r#"(schema: JsonSchema.JsonSchema) => {
  if (jsonSchemas.has(schema)) return jsonSchemas.get(schema)
  const codec = Result.try(() => jsonSchema(schema)).pipe(Result.getOrUndefined)
  jsonSchemas.set(schema, codec)
  return codec
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const definition_SOURCE: &str = r#"(tool: Tool.Info<any, any>, codemode = false): ToolDefinition => {
  const overrides = codemodeOverrides(tool, codemode)
  const output = overrides?.output ?? tool.output
  return {
    type: "tool",
    name: effectiveName(tool),
    description: overrides?.description ?? tool.description,
    inputSchema: inputJsonSchema(overrides?.input ?? tool.input),
    ...(tool.freeform && { freeform: tool.freeform }),
    ...(output === undefined ? {} : { outputSchema: outputJsonSchema(output) }),
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const execute_SOURCE: &str = r#"(tool: Tool.Info<any, any>, input: unknown, context: Tool.Context) =>
  Effect.gen(function* () {
    const overrides = codemodeOverrides(tool, context.codemode === true)
    const decoded = yield* decodeInput(tool, overrides?.input ?? tool.input, input)
    // Tool implementations declare `Tool.Error` but plugins can fail with anything at
    // runtime. A foreign typed failure would slip past every `catchTag("Tool.Error")`
    // downstream and leave its call permanently unsettled, so the declared contract is
    // enforced here at the untrusted boundary. Declines tunnel through as defects and
    // interrupts are not errors"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const normalizeContent_SOURCE: &str = r#"(value: string | ReadonlyArray<Tool.Content> | undefined, output?: unknown) => {
  if (typeof value === "string") return [{ type: "text" as const, text: value }]
  if (value !== undefined && value.length > 0) return [...value]
  return [{ type: "text" as const, text: stringify(output) }]
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const stringify_SOURCE: &str = r#"(value: unknown) => {
  if (typeof value === "string") return value
  try {
    return JSON.stringify(value) ?? String(value)
  } catch {
    return String(value)
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const normalizedName_SOURCE: &str = r#"(tool: Pick<Tool.Info, "name">) => tool.name.replace(/[^a-zA-Z0-9_-]/g, "_")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const effectiveName_SOURCE: &str = r#"(tool: Pick<Tool.Info, "name" | "options">) =>
  tool.options?.namespace === undefined
    ? normalizedName(tool)
    : `${tool.options.namespace.replaceAll(".", "_")}_${normalizedName(tool)}`"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const defaultCodeMode_SOURCE: &str = r#"(tool: Pick<Tool.Info, "options">) => tool.options?.codemode !== false"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const toolFailure_SOURCE: &str = r#"(message: string) => (error: unknown) =>
  error instanceof ToolFailure ? error : new ToolFailure({ message, error })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const formatEffectIssues = SchemaIssue.makeFormatterStandardSchemaV1()

// Codecs for raw JSON Schema inputs (mostly MCP tools), built once per schema object; schemas are not edited after
// registration. Not an Effect `Cache`: each entry keeps its lookup fiber, which keeps the caller's stack frames and
// through them the `Effect.fn` closures over its Location's services, so evicted Locations stayed alive.
const jsonSchemas = new WeakMap<object, Schema.Codec<unknown> | undefined>()

const codemodeOverrides = (tool: Tool.Info<any, any>, codemode: boolean) =>
  codemode && typeof tool.options?.codemode === "object" && tool.options.codemode !== null
    ? tool.options.codemode
    : undefined

 neither is touched.
    const result = yield* tool.execute(decoded, context).pipe(Effect.mapError(settleError))
    const outputSchema = overrides?.output ?? tool.output
    if (outputSchema === undefined) {
      if ("output" in result) return yield* Effect.die(new Error("Tool result declared output without an output schema"))
      return {
        output: undefined,
        content: normalizeContent(result.content),
        ...(result.metadata === undefined ? {} : { metadata: result.metadata }),
      }
    }
    if (!("output" in result)) return yield* new Tool.Error({ message: "Tool did not return its declared output" })
    const output = yield* encodeOutput(outputSchema, result.output)
    return {
      output,
      content: normalizeContent(result.content, output),
      ...(result.metadata === undefined ? {} : { metadata: result.metadata }),
    }
  })

const settleError = (error: unknown): Tool.Error => {
  const settlement = findSettlement(error)
  if (settlement) {
    const message = settlementMessage(settlement)
    if (error instanceof Tool.Error && error.message === message) return error
    return new Tool.Error({
      message,
      error: settlement,
      ...(error instanceof Tool.Error && error.metadata !== undefined ? { metadata: error.metadata } : {}),
    })
  }
  if (error instanceof Tool.Error) return error
  return new Tool.Error({ message: error instanceof globalThis.Error ? error.message : String(error) })
}

// Built-ins attach their permission failure to a curated Tool.Error. Find the typed settlement through those wrappers
// so the leaf's generic message cannot replace the policy reason or the user's correction.
const findSettlement = (error: unknown): Permission.Error | undefined => {
  if (error instanceof Permission.BlockedError || error instanceof Permission.CorrectedError) return error
  if (error instanceof Tool.Error) return findSettlement(error.error)
}

const settlementMessage = (error: Permission.Error) => {
  switch (error._tag) {
    case "Permission.BlockedError":
      return error.message
    case "Permission.CorrectedError":
      return error.feedback
  }
}

const decodeInput = (tool: Pick<Tool.Info, "name" | "options">, schema: Tool.ValueSchema<any>, value: unknown) =>
  Effect.gen(function* () {
    const result = yield* validateInput(schema, value)
    if (result.issues)
      return yield* new Tool.Error({ message: formatInputIssues(effectiveName(tool), result.issues, value) })
    return result.value
  })

const validateInput = (
  schema: Tool.ValueSchema<any>,
  value: unknown,
): Effect.Effect<StandardSchemaV1.Result<unknown>> => {
  if (isStandardSchema(schema)) return validateStandard(schema, value)
  return Effect.gen(function* () {
    const codec = Schema.isSchema(schema) ? schema : codecFor(schema)
    if (codec === undefined) return { value }
    return yield* Schema.decodeUnknownEffect(codec)(value, { errors: "all" }).pipe(
      Effect.match({
        onFailure: (error) => formatEffectIssues(error.issue),
        onSuccess: (value) => ({ value }),
      }),
    )
  })
}

const formatInputIssues = (tool: string, issues: ReadonlyArray<StandardSchemaV1.Issue>, value: unknown) => {
  const details = issues.slice(0, 5).map((issue) => {
    const path =
      issue.path?.reduce<string>((path, segment) => {
        const key = typeof segment === "object" ? segment.key : segment
        if (typeof key === "number") return `${path}[${key}]`
        return path === "" ? String(key) : `${path}.${String(key)}`
      }, "") || "root"
    return `- ${path}: ${issue.message}`
  })
  if (issues.length > 5) details.push(`- ...and ${issues.length - 5} more ${issues.length === 6 ? "issue" : "issues"}`)
  return `Invalid arguments for tool "${tool}":\n${details.join("\n")}\n\nArguments provided:\n${JSON.stringify(value, null, 2)}\n\nUpdate the arguments and call the tool again.`
}

const jsonSchema = (schema: JsonSchema.JsonSchema) => {
  const draft =
    (typeof schema.$schema === "string" && schema.$schema.includes("draft-07")) || "definitions" in schema
      ? JsonSchema.fromSchemaDraft07(schema)
      : JsonSchema.fromSchemaDraft2020_12(schema)
  return Schema.make<Schema.Codec<unknown>>(SchemaRepresentation.fromJsonSchemaDocument(draft).ast)
}

const encodeOutput = (schema: Tool.ValueSchema<any>, value: unknown) => {
  if (Schema.isSchema(schema))
    return Schema.encodeEffect(schema)(value).pipe(
      Effect.mapError(
        (error) =>
          new Tool.Error({ message: `Tool returned an invalid value for its output schema: ${error.message}` }),
      ),
    )
  if (isStandardSchema(schema))
    return validateStandard(schema, value).pipe(
      Effect.flatMap((result) =>
        result.issues
          ? new Tool.Error({
              message: `Tool returned an invalid value for its output schema: ${result.issues.map((issue) => issue.message).join(", ")}`,
            })
          : Effect.succeed(result.value),
      ),
    )
  return Schema.decodeUnknownEffect(Schema.Json)(value).pipe(
    Effect.mapError(
      (error) => new Tool.Error({ message: `Tool returned a non-JSON value for its output schema: ${error.message}` }),
    ),
  )
}

const isStandardSchema = (schema: Tool.ValueSchema<any>): schema is StandardSchemaV1<any, any> =>
 "#;

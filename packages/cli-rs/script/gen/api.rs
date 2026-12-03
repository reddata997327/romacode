//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/script/gen/api.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { compile, type Endpoint } from "@romacode/httpapi-codegen"
//   import { ClientApi, clientNamespace, groupNames, promiseOmitEndpoints } from "@romacode/protocol/client"
//   import { Schema, SchemaAST, SchemaRepresentation } from "effect"
//   import { HttpApiSchema } from "effect/http-api"
//   import { emitMethod, type Field, type Method } from "../rust/methods.ts"
//   import { pascal, Types } from "../rust/types.ts"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Generates Rust API types and endpoints from ClientApi.






const root = new URL("..", import.meta.url).pathname.replace(/script\/$/, "")
const directory = `${root}crates/api/src/generated`
const typesFile = `${root}crates/api-types/src/types.rs`
const clientFile = `${root}crates/api-types/src/client.rs`
const operationsFile = `${root}crates/plugin/src/operations.json`
const samplesFile = `${root}crates/plugin/src/client-samples.json`
const resolveEncoding = SchemaAST.resolveAt<{ readonly _tag: string }>("~httpApiEncoding")
// As `resolveHttpApiStatus` in httpapi-codegen: a no-content success (204) keeps its status on the
// context annotations.
const resolveStatus = (ast: SchemaAST.AST) =>
  SchemaAST.resolveAt<number>("httpApiStatus")(ast) ??
  (ast.checks === undefined ? (ast.context?.annotations?.httpApiStatus as number | undefined) : undefined)

const contract = compile(ClientApi, { groupNames, omitEndpoints: promiseOmitEndpoints, namespace: clientNamespace })

type Root = { readonly ast: SchemaAST.AST }
const roots: Array<Root> = []
const add = (ast: SchemaAST.AST) => {
  const item = { ast }
  roots.push(item)
  return item
}

const plans = contract.groups.flatMap((group) =>
  group.endpoints.map((endpoint) => {
    const opaque = endpoint.payloads[0] !== undefined && !flattenable(endpoint.payloads[0])
    const binaryBody =
      endpoint.payloads[0] !== undefined && resolveEncoding(endpoint.payloads[0].ast)?._tag === "Uint8Array"
    const sources = {
      params: endpoint.params,
      query: endpoint.query,
      headers: endpoint.headers,
      payload: endpoint.payloads[0],
    }
    const fields = endpoint.input.map((field) => {
      const schema = sources[field.source]!
      if (opaque && field.source === "payload")
        return { ...field, root: binaryBody ? undefined : add(Schema.toEncoded(schema).ast) }
      const ast = (field.source === "query" ? Schema.toType(schema) : Schema.toEncoded(schema)).ast
      if (!SchemaAST.isObjects(ast)) throw new Error(`Input schema must be a struct: ${endpoint.operation.name}`)
      const property = ast.propertySignatures.find((item) => item.name === field.name)!
      return { ...field, root: add(property.type) }
    })
    const wildcard = endpoint.endpoint.path.endsWith("*")
      ? [
          {
            name: endpoint.input.some((field) => field.name === "path") ? "wildcard" : "path",
            source: "wildcard" as const,
            optional: false,
            root: undefined,
          },
        ]
      : []
    const success = endpoint.successes[0]
    const kind = streamKind(success)
    const output = (() => {
      if (kind === "sse") return add(sseData(success))
      if (HttpApiSchema.isNoContent(success.ast) || resolveEncoding(success.ast)?._tag === "Uint8Array")
        return undefined
      const ast = Schema.toEncoded(success).ast
      if (!endpoint.unwrapData) return add(ast)
      if (!SchemaAST.isObjects(ast)) throw new Error(`Invalid data envelope: ${endpoint.operation.name}`)
      return add(ast.propertySignatures.find((item) => item.name === "data")!.type)
    })()
    for (const error of endpoint.errors) add(Schema.toEncoded(error.schema).ast)
    const successKind: Method["success"] =
      kind === "sse"
        ? "sse"
        : HttpApiSchema.isNoContent(success.ast)
          ? "empty"
          : resolveEncoding(success.ast)?._tag === "Uint8Array"
            ? "binary"
            : endpoint.unwrapData
              ? "data"
              : "json"
    return { group, endpoint, opaque, binaryBody, fields: [...fields, ...wildcard], output, success: successKind }
  }),
)

const document = SchemaRepresentation.toRepresentations(
  normalize(roots.map((item) => item.ast)) as [SchemaAST.AST, ...Array<SchemaAST.AST>],
)
const representation = new Map(roots.map((item, index) => [item, document.representations[index]]))
const types = new Types(document.references)
for (const name of ["Client", "Call", "Error", "SseResponse", "Reply", "Sse"]) types.name(name)

const methods = plans.map((plan) =>
  emitMethod(types, {
    group: plan.group,
    endpoint: plan.endpoint,
    prefix: `${pascal(plan.group.identifier)}${plan.endpoint.clientPath.map(pascal).join("")}`,
    opaque: plan.opaque,
    binaryBody: plan.binaryBody,
    fields: plan.fields.map(
      (field): Field => ({
        name: field.name,
        source: field.source,
        optional: field.optional,
        representation: field.root === undefined ? undefined : representation.get(field.root),
      }),
    ),
    success: plan.success,
    output: plan.output === undefined ? undefined : representation.get(plan.output),
    successStatus: resolveStatus(plan.endpoint.successes[0].ast) ?? 200,
  }),
)
// Declared error bodies get types too, for `DeclaredError::decode`, which checks their tag.
const tagged = new Set<string>()
for (const ref of Object.keys(document.references)) {
  if (!/Error$/.test(ref)) continue
  const name = types.type({ _tag: "Reference", $ref: ref }, ref)
  const body = types.deref(document.references[ref])
  if (body._tag !== "Objects" || tagged.has(name) || !/^[A-Z][A-Za-z0-9]*$/.test(name)) continue
  const tag = ["_tag", "name"]
    .map((key) => body.propertySignatures.find((property) => property.name === key))
    .map((property) => (property === undefined ? undefined : types.deref(property.type)))
    .find((type) => type?._tag === "Literal" && typeof type.literal === "string")
  if (tag?._tag !== "Literal") continue
  tagged.add(name)
  types.items.push(
    `impl crate::TaggedError for ${name} {\n    const TAG: &'static str = ${JSON.stringify(tag.literal)};\n}`,
  )
}
// The streamed events the store applies and drops, decoded without allocating their strings.
types.views([
  "SessionTextDelta",
  "SessionReasoningDelta",
  "SessionToolInputDelta",
  "SessionCompactionDelta",
])
types.items.push(types.tagModule())

const header = "// Generated by script/gen/api.ts from ClientApi. Do not edit.\n"
await Bu"#;

//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/script/rust/methods.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Endpoint, Group } from "@romacode/httpapi-codegen"
//   import type { SchemaRepresentation } from "effect"
//   import { example, fieldType } from "./example.ts"
//   import { pascal, snake, type Types } from "./types.ts"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Field {
    pub name: String,
    pub source: String /* "params" | "query" | "headers" | "payload" | "wildcard" */,
    pub optional: bool,
    pub representation: String /* SchemaRepresentation.Representation */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Method {
    pub group: Group,
    pub endpoint: Endpoint,
    pub prefix: String,
    pub fields: String /* ReadonlyArray<Field> */,
    pub opaque: bool,
    pub binaryBody: bool,
    pub success: String /* "json" | "data" | "empty" | "binary" | "sse" */,
    pub output: String /* SchemaRepresentation.Representation */,
    pub successStatus: f64,
}
pub type Operation = String /* {
  readonly method: string
  readonly path: string
  /**
   * Each input field: its name, where it goes, whether it may be left out, and the type of a path, query or header
   * field (`null` for a payload field, which the script stub types from the OpenAPI document).
   
  readonly fields: ReadonlyArray<readonly [string, Field["source"], boolean, string | null]>
  /** `object`: the payload fields make an object */; // original: type Operation = {
  readonly method: string
  readonly path: string
  /**
   * Each input field: its name, where it goes, whether it may be left out, and the type of a path, query or header
   * field (`null` for a payload field, which the script stub types from the OpenAPI document).
   
  readonly fields: ReadonlyArray<readonly [string, Field["source"], boolean, string | null]>
  /** `object`: the payload fields make an object
pub fn emitMethod(_types: Types, _method: Method) {
    // const name = snake(
    //     [...method.group.path, ...method.endpoint.clientPath].map((part) => snake(part).replace(/^r#/, "")).join("_"),
    //   )
    //   const idents = new Map<Field, string>()
    //   for (const field of method.fields) {
    //     let ident = snake(field.name)
    //     for (let i = 2; [...idents.values()].includes(ident); i++) ident = `${snake(field.name)}_${i}`
    //     idents.set(field, ident)
    //   }
    //   const input = method.fields.length === 0 ? undefined : types.name(`${method.prefix}Input`)
    //   if (input !== undefined) {
    //     const lines = method.fields.map((field) => {
    //       // Every endpoint shares the `location` query shape; name it for what it is, not for the first endpoint.
    //       const hint =
    //         field.source === "query" && field.name === "location"
    //           ? "LocationQueryInput"
    //           : `${method.prefix}Input${pascal(field.name)}`
    //       const type =
    //         method.binaryBody && field.source === "payload"
    //           ? "bytes::Bytes"
    //           : field.representation === undefined
    //             ? "String"
    //             : (types.field(field.representation, field.optional, hint)?.type ?? "()")
    //       return { line: `    pub ${idents.get(field)}: ${type},`, type }
    //     })
    //     const defaults = lines.every((line) => types.isDefault(line.type) || line.type === "bytes::Bytes")
    //     types.items.push(
    //       `/// Input of \`Client::${name.replace(/^r#/, "")}\`.\n#[derive(Debug, Clone, PartialEq${defaults ? ", Default" : ""})]\npub struct ${input} {\n${lines.map((line) => line.line).join("\n")}\n}`,
    //     )
    //   }
    //   const outputName = types.name(`${method.prefix}Output`)
    //   const output = (() => {
    //     if (method.success === "empty") return "()"
    //     if (method.success === "binary") return "bytes::Bytes"
    //     const representation = method.output!
    //     if (representation._tag === "Objects" && representation.propertySignatures.length > 0) {
    //       return types.objects(representation, outputName, outputName)
    //     }
    //     const type = types.type(representation, outputName)
    //     types.items.push(`/// Output of \`Client::${name.replace(/^r#/, "")}\`.\npub type ${outputName} = ${type};`)
    //     return outputName
    //   })()
    //
    //   const path = pathTemplate(method, idents)
    //   const access = (field: Field) => `input.${idents.get(field)}`
    //   const statements = method.fields.flatMap((field) => {
    //     const call =
    //       field.source === "query"
    //         ? `call.query(${JSON.stringify(field.name)}, VALUE);`
    //         : field.source === "headers"
    //           ? `call.header(${JSON.stringify(field.name)}, VALUE);`
    //           : field.source === "payload"
    //             ? method.binaryBody
    //               ? `call.bytes(${access(field)}.clone());`
    //               : method.opaque
    //                 ? "call.json(VALUE);"
    //                 : `call.field(${JSON.stringify(field.name)}, VALUE);`
    //             : undefined
    //     if (call === undefined) return []
    //     if (field.optional)
    // // ... (truncated 67 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Emits, per endpoint: the request builder in `romacode-api-types` (`client::<name>`, typed by
// its output, with no transport), the `Client` method that sends it, the endpoint's row of the operations table the
// script carrier's `client` builds requests from, and a probe that builds the request from JSON, for the table test
// (`typed-client`).




/** A row of the operations table: what a script carrier needs to build the request (`crates/plugin/src/client.rs`). */
 `json`: the payload field is the body; `bytes`: a byte body. */
  readonly body: "object" | "json" | "bytes" | null
  readonly reply: Method["success"]
}



/** The path with its parameters: a literal when it has none, else the `format!` that fills them. */
function pathTemplate(method: Method, idents: Map<Field, string>) {
  const params = new Map(method.fields.filter((field) => field.source === "params").map((field) => [field.name, field]))
  const wildcard = method.fields.find((field) => field.source === "wildcard")
  const source = wildcard === undefined ? method.endpoint.endpoint.path : method.endpoint.endpoint.path.slice(0, -1)
  const args: Array<string> = []
  const template = source
    .split(/(:[A-Za-z_][A-Za-z0-9_]*)/g)
    .filter(Boolean)
    .map((segment) => {
      if (!segment.startsWith(":")) return segment.replaceAll("{", "{{").replaceAll("}", "}}")
      const field = params.get(segment.slice(1))
      if (field === undefined) throw new Error(`Missing path parameter: ${segment}`)
      args.push(`call.param(&input.${idents.get(field)})`)
      return "{}"
    })
    .join("")
  if (wildcard !== undefined) args.push(`path_wildcard(&input.${idents.get(wildcard)})`)
  if (args.length === 0) return { literal: `${JSON.stringify(template)}.to_owned()`, format: undefined }
  return {
    literal: undefined,
    format: `format!(${JSON.stringify(template + (wildcard === undefined ? "" : "{}"))}, ${args.join(", ")})`,
  }
}"#;

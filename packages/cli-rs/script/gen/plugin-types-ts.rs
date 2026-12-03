//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/script/gen/plugin-types-ts.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Writes crates/plugin/src/script/romacode-plugin.d.ts: the ambient declaration of `romacode:plugin`.
// Emits only the contract definitions (crates/plugin-abi/schema/v2.json) and HTTP API schemas (openapi.json)
// reachable from the script plugin surface; `Setup`, `Read`, `Host` and `View` match crates/plugin/src/bindings.rs.
type Schema = {
  $ref?: string
  type?: string | string[]
  enum?: (string | number | boolean | null)[]
  const?: string | number | boolean | null
  description?: string
  properties?: Record<string, Schema>
  required?: string[]
  additionalProperties?: boolean | Schema
  items?: Schema
  prefixItems?: Schema[]
  oneOf?: Schema[]
  anyOf?: Schema[]
  not?: Schema
  allOf?: Schema[]
}

type Route = {
  operationId: string
  requestBody?: { content: Record<string, { schema: Schema }> }
  responses: Record<string, { content?: Record<string, { schema: Schema }> }>
}

type Operation = {
  method: string
  path: string
  fields: Array<[string, "params" | "query" | "headers" | "payload" | "wildcard", boolean, string | null]>
  body: "object" | "json" | "bytes" | null
  reply: "json" | "data" | "empty" | "binary" | "sse"
}

const root = new URL("../..", import.meta.url).pathname
const schema = (await Bun.file(`${root}crates/plugin-abi/schema/v2.json`).json()) as {
  $defs: Record<string, Schema>
  "x-abi": { major: number; minor: number }
}
const openapi = (await Bun.file(`${root}../protocol/openapi.json`).json()) as {
  components: { schemas: Record<string, Schema> }
  paths: Record<string, Record<string, Route>>
}
const components = openapi.components.schemas
const operations = (await Bun.file(`${root}crates/plugin/src/operations.json`).json()) as Record<string, Operation>

const usedDefs = new Set<string>()
const reached = new Map<string, string>()

function server(name: string) {
  if (!components[name]) throw new Error(`plugin-types-ts: openapi.json has no schema ${name}`)
  const joined = name
    .split(/[^A-Za-z0-9]+/)
    .filter(Boolean)
    .map((part) => part[0].toUpperCase() + part.slice(1))
    .join("")
  const tsName = schema.$defs[joined] ? `Api${joined}` : joined
  const known = reached.get(tsName)
  if (known !== undefined && known !== name) throw new Error(`plugin-types-ts: ${known} and ${name} are both ${tsName}`)
  reached.set(tsName, name)
  return tsName
}

function reference(fragment: string, indent: string): string {
  const [name, ...rest] = fragment.replace(/^\/components\/schemas\//, "").split("/")
  if (rest.length === 0) return server(name)
  const part = rest.reduce<unknown>(
    (at, step) =>
      at && typeof at === "object"
        ? (at as Record<string, unknown>)[step.replace(/~1/g, "/").replace(/~0/g, "~")]
        : undefined,
    components[name],
  )
  if (!part || typeof part !== "object") throw new Error(`plugin-types-ts: openapi.json has no ${fragment}`)
  return ts(part as Schema, indent)
}

function resolved(target: Schema): Schema {
  const fragment = target.$ref?.split("#")[1]
  if (!fragment?.startsWith("/components/schemas/")) return target
  return resolved(components[fragment.slice("/components/schemas/".length)])
}

// Translates the Luau-syntax field types in `operations.json` (`script/rust/example.ts`) into TypeScript.
function translateFieldType(raw: string): { type: string; optional: boolean } {
  let at = 0
  const skip = () => {
    while (at < raw.length && /\s/.test(raw[at])) at++
  }
  const expect = (char: string) => {
    skip()
    if (raw[at] !== char) throw new Error(`plugin-types-ts: expected '${char}' in ${raw}`)
    at++
  }
  const parseUnion = (): string => {
    const parts = [parseAtom()]
    while ((skip(), raw[at] === "|")) {
      at++
      parts.push(parseAtom())
    }
    const unique = [...new Set(parts)]
    return unique.length === 1 ? unique[0] : unique.join(" | ")
  }
  const parseAtom = (): string => {
    skip()
    let base: string
    if (raw[at] === "(") {
      at++
      const inner = parseUnion()
      expect(")")
      base = inner.includes(" | ") ? `(${inner})` : inner
    } else if (raw[at] === '"') {
      const start = at++
      while (at < raw.length && raw[at] !== '"') at += raw[at] === "\\" ? 2 : 1
      at++
      base = raw.slice(start, at)
    } else if (raw[at] === "{") {
      base = parseTable()
    } else {
      const start = at
      while (at < raw.length && /[A-Za-z0-9_]/.test(raw[at])) at++
      const ident = raw.slice(start, at)
      if (!ident) throw new Error(`plugin-types-ts: unexpected token at ${at} in ${raw}`)
      base = ident === "any" ? "unknown" : ident
    }
    skip()
    if (raw[at] !== "?") return base
    at++
    return base === "unknown" ? "unknown" : `${base} | undefined`
  }
  const parseTable = (): string => {
    at++
    skip()
    if (raw.slice(at).startsWith("[string]:")) {
      at += "[string]:".length
      const value = parseUnion()
      expect("}")
      return `Record<string, ${value}>`
    }
    const isObject = /^(\[[^\]]+\]|[A-Za-z_][A-Za-z0-9_]*)\s*:/.test(raw.slice(at))
    if (!isObject) {
      const item = parseUnion()
      expect("}")
      return arrayOf(stripParens(item))
    }
    const entries: string[] = []
    while ((skip(), raw[at] !== "}")) {
      const name = raw[at] === "[" ? (at++, ((v) => (expect("]"), v))(parseAtom())) : parseIdent()
      expect(":")
      const parsed = splitOptional(parseUnion())
      entries.push(`${name}${parsed.optional ? "?" : ""}: ${parsed.type}`)
      skip()
      if (raw[at] === ",") at++
    }
    at++
    return `{ ${entries.join("; ")} }`
  }
  const parseIdent = () => {
    const start = at
    while (at < raw.length && /[A-Za-z0-9_]/.test(raw[at])) at++
    return raw.slice(start, at)
  }
  const result = parseUnion()
  skip()
  if (at !== raw.length) throw new Error(`plugin-types-ts: trailing input at ${at} in ${raw}`)
  return splitOptional(stripParens(result))
}

function splitOptional(type: string): { type: string; optional: boolean } {
  if (type.endsWith(" | "#;

//! Rust counterpart of the TypeScript module `romacode/packages/core/script/generate-api-skill.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import fs from "node:fs/promises"
//   import path from "node:path"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const directory_SOURCE: &str = r#"path.join(import.meta.dir, "../src/plugin/skill/romacode")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (async in the original, returns Promise<Record<string, string>>).
pub fn render() {
    // const document: Document = await Bun.file(path.join(import.meta.dir, "../../protocol/openapi.json")).json()
    //   const schemas = document.components?.schemas ?? {}
    //   const endpoints = Object.entries(document.paths)
    //     .filter(([route]) => route.startsWith("/api/"))
    //     .flatMap(([route, methods]) =>
    //       METHODS.flatMap((method) => {
    //         const operation = methods[method]
    //         const experimental = route.startsWith("/api/experimental/")
    //         if (
    //           !operation ||
    //           operation.deprecated ||
    //           !SHOWN.some((pattern) => matches(pattern, `${method.toUpperCase()} ${route}`))
    //         )
    //           return []
    //         return [
    //           {
    //             method: method.toUpperCase(),
    //             path: route,
    //             segments: segments(route, experimental),
    //             experimental,
    //             operation,
    //           },
    //         ]
    //       }),
    //     )
    //   const top = Map.groupBy(endpoints, (endpoint) => endpoint.segments[0]!)
    //   const rendered = Array.from(top.keys())
    //     .toSorted()
    //     .flatMap((name) => partition(name, top.get(name)!, 1, schemas))
    //   const index = [
    //     ...INDEX_HEADER,
    //     ...rendered.flatMap(([name, items]) => [
    //       `## api/${name}.md`,
    //       "",
    //       ...items.map((endpoint) => `- ${heading(endpoint)}: ${endpoint.operation.summary ?? ""}`.trimEnd()),
    //       "",
    //     ]),
    //   ]
    //   return {
    //     "api.md": `${index.join("\n").trimEnd()}\n`,
    //     ...Object.fromEntries(rendered.map(([name, , content]) => [`api/${name}.md`, content])),
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Writes the `romacode` skill's API reference (`skill://romacode/api.md` and `api/<group>.md`) from the protocol's
// OpenAPI document. Protocol's `bun run generate` runs it after writing openapi.json; `bun run generate:api-skill` from
// packages/core runs it alone. test/romacode-api-skill.test.ts fails when the files are stale.



type Schema = {
  readonly $ref?: string
  readonly type?: string | ReadonlyArray<string>
  readonly enum?: ReadonlyArray<unknown>
  readonly const?: unknown
  readonly properties?: Readonly<Record<string, Schema>>
  readonly required?: ReadonlyArray<string>
  readonly items?: Schema
  readonly additionalProperties?: boolean | Schema
  readonly anyOf?: ReadonlyArray<Schema>
  readonly oneOf?: ReadonlyArray<Schema>
  readonly allOf?: ReadonlyArray<Schema>
  readonly description?: string
}

type Parameter = {
  readonly name: string
  readonly in: string
  readonly required?: boolean
  readonly description?: string
  readonly schema?: Schema
}

type Operation = {
  readonly summary?: string
  readonly description?: string
  readonly deprecated?: boolean
  readonly parameters?: ReadonlyArray<Parameter>
  readonly requestBody?: { readonly content?: Readonly<Record<string, { readonly schema?: Schema }>> }
  readonly responses?: Readonly<
    Record<string, { readonly content?: Readonly<Record<string, { readonly schema?: Schema }>> }>
  >
}

type Document = {
  readonly paths: Readonly<Record<string, Readonly<Record<string, Operation>>>>
  readonly components?: { readonly schemas?: Readonly<Record<string, Schema>> }
}

type Endpoint = {
  readonly method: string
  readonly path: string
  readonly segments: ReadonlyArray<string>
  readonly experimental: boolean
  readonly operation: Operation
}

// Endpoints the reference documents, as `METHOD /path` with `*` matching anything. Anything not listed, including new
// routes, stays out until it's added here.
const SHOWN = [
  // Sessions: hand work to other sessions, follow it and answer what they ask.
  "GET /api/session",
  "POST /api/session",
  "GET /api/session/active",
  "GET /api/session/{sessionID}",
  "PATCH /api/session/{sessionID}",
  "POST /api/session/{sessionID}/fork",
  "POST /api/session/{sessionID}/agent",
  "POST /api/session/{sessionID}/model",
  "POST /api/session/{sessionID}/prompt",
  "POST /api/session/{sessionID}/command",
  "POST /api/session/{sessionID}/synthetic",
  "POST /api/session/{sessionID}/compact",
  "POST /api/session/{sessionID}/interrupt",
  "POST /api/session/{sessionID}/generate",
  "POST /api/experimental/session/{sessionID}/wait",
  "GET /api/session/{sessionID}/context",
  "GET /api/session/{sessionID}/diff",
  "* /api/session/{sessionID}/inbox*",
  "GET /api/session/{sessionID}/message*",
  "GET /api/session/{sessionID}/form*",
  "POST /api/session/{sessionID}/form/{formID}/reply",
  "GET /api/session/{sessionID}/permission*",
  "GET /api/form",
  "GET /api/permission/request",
  // Scheduling.
  "* /api/experimental/automation*",
  // Where the session is: location, projects, worktrees and version control.
  "* /api/location*",
  "* /api/project*",
  "* /api/worktree*",
  "* /api/vcs*",
  // What's available.
  "GET /api/info",
  "GET /api/agent*",
  "GET /api/command",
  "GET /api/skill",
  "GET /api/model*",
  "GET /api/provider*",
  // Generation, and the stored blobs it returns.
  "* /api/experimental/generate*",
  "* /api/experimental/blob*",
]

const INDEX_HEADER = [
  "# Romacode HTTP API",
  "",
  'Call any endpoint below from Code Mode with `fetch("romacode:///api/...")`. Each group\'s file lists its parameters, bodies and responses.',
  "",
  "- `current` in place of a session ID names the calling session, as in `romacode:///api/session/current`.",
  "- Requests use the session's directory unless the `location[directory]` query or `x-romacode-directory` header sets one.",
  "- Failed requests return a non-2xx status with `{ _tag, message }`.",
  "",
]

const METHODS = ["get", "post", "put", "patch", "delete"]
// Types written out longer than this list only their field names.
const COMPACT = 240
// Groups larger than this split into a folder by their next literal path segment.
const SPLIT_BYTES = 8192



// Literal path segments after /api/ (or /api/experimental/), dropping {param} segments.
function segments(route: string, experimental: boolean) {
  return route
    .slice(experimental ? "/api/experimental/".length : "/api/".length)
    .split("/")
    .filter((segment) => segment.length > 0 && !segment.startsWith("{"))
}

// Splits a group into a subfolder by its next literal path segment whenever its rendered file exceeds SPLIT_BYTES.
function partition(
  prefix: string,
  endpoints: ReadonlyArray<Endpoint>,
  depth: number,
  schemas: Readonly<Record<string, Schema>>,
): ReadonlyArray<readonly [string, ReadonlyArray<Endpoint>, string]> {
  const content = renderGroup(prefix, endpoints, schemas)
  if (Buffer.byteLength(content) <= SPLIT_BYTES) return [[prefix, endpoints, content]]
  const buckets = Map.groupBy(endpoints, (endpoint) => endpoint.segments[depth] ?? "index")
  if (buckets.size <= 1) return [[prefix, endpoints, content]]
  const keys = Array.from(buckets.keys()).toSorted((a, b) =>
    a === "index" ? -1 : b === "index" ? 1 : a.localeCompare(b),
  )
  return keys.flatMap((key) => {
    const items = buckets.get(key)!
    const child = `${prefix}/${key}`
    if (key === "index") return [[child, items, renderGroup(child, items, schemas)] as const]
    return partition(child, items, depth + 1, schemas)
  })
}

function renderGroup(name: string, endpoints: ReadonlyArray<Endpoint>, schemas: Readonly<Record<string, Schema>>) {
  const types = new Set<string>()
  const format = (schema: Schema | undefined) => formatSchema(schema, schemas, types)
  const sections = endpoints.map((endpoint) => {
    const operation = endpoint.operation
    const description = (operation.description ?? operation.summary ?? "").split("Experimental:")[0]!.trim()
    // Path para"#;

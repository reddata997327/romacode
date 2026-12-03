//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/oracle/F.7-folds.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { CreateDataInput } from "@romacode/client/solid"
//   import type { RomacodeEvent, SessionMessageInfo } from "@romacode/client/promise"
//   import { records } from "../lib/records"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// P-ORACLE for the event fold of crates/store: runs every V2Event variant
// through TypeScript's createData, once on an empty store and once on a loaded one, and records what the store holds
// afterwards and which reads the event started. Writes parity/fixtures/F.7/folds.json; crates/store/tests/
// fold_oracle.rs folds the same events with `Data::apply` against the same routes and compares field by field.
//
// Each event is sampled from its schema in packages/protocol/openapi.json, so a new variant is covered when the
// fixture is regenerated, then given the IDs of the loaded state. A difference that is a recorded deviation is
// listed in `allow` below with its deviation file; any other difference fails the Rust test.
//
// The TUI uses Solid's browser build, whose effects and stores react; the script runs itself again under
// `bun --conditions=browser` when started without it.



if (process.env.F7_BROWSER !== "1") {
  const proc = Bun.spawnSync(["bun", "--conditions=browser", "run", import.meta.path], {
    env: { ...process.env, F7_BROWSER: "1" },
    stdout: "inherit",
    stderr: "inherit",
  })
  process.exit(proc.exitCode ?? 1)
}

const { createRoot } = await import("solid-js")
const { createData } = await import("@romacode/client/solid")
const { Romacode } = await import("@romacode/client/promise")

type Schema = Record<string, unknown> & {
  $ref?: string
  const?: unknown
  enum?: unknown[]
  anyOf?: Schema[]
  oneOf?: Schema[]
  allOf?: Schema[]
  type?: string
  properties?: Record<string, Schema>
  required?: string[]
  prefixItems?: Schema[]
  items?: Schema
  minItems?: number
  minimum?: number
  pattern?: string
  not?: Schema
}

// Differences that are recorded deviations: `case` is `<event>@<state>`, `field` a top-level observation field
// with its first key (`messages.ses_a`).
const allow: { case: string; field: string; deviation: string }[] = [
  { case: "server.connected@loaded", field: "requests", deviation: "D01a-store-core.md" },
  {
    case: "session.model.selected#no-previous@loaded",
    field: "messages.ses_a",
    deviation: "O89-model-switch-previous.md",
  },
  // The loaded message already holds text and reasoning part 0, so the minimal start (ordinal 0) is a replay.
  { case: "session.text.started@loaded", field: "messages.ses_a", deviation: "O5-text-started-replay.md" },
  { case: "session.reasoning.started@loaded", field: "messages.ses_a", deviation: "O5-text-started-replay.md" },
]

const SESSIONS = ["ses_a", "ses_b"]
const DIRECTORY = "/project"
const location = { directory: DIRECTORY }

const openapi = await Bun.file(new URL("../../../protocol/openapi.json", import.meta.url)).json()
const schemas = openapi.components.schemas as Record<string, Schema>

// A minimal value of `schema`: required properties only, the first enum value and union branch.
function sample(schema: Schema): unknown {
  if (schema.$ref) return sample(schemas[schema.$ref.slice("#/components/schemas/".length)]!)
  if ("const" in schema) return schema.const
  if (schema.enum) return schema.enum[0]
  const union = schema.anyOf ?? schema.oneOf
  if (union) return sample(union.find((branch) => branch.type !== "null") ?? union[0]!)
  if (schema.allOf) return Object.assign({}, ...schema.allOf.map(sample))
  if (schema.not) return {}
  if (schema.type === "object" || schema.properties)
    return Object.fromEntries((schema.required ?? []).map((key) => [key, sample(schema.properties![key]!)]))
  if (schema.type === "array") {
    if (!schema.minItems) return []
    return Array.from({ length: schema.minItems }, (_, index) => sample(schema.prefixItems?.[index] ?? schema.items!))
  }
  if (schema.type === "string") return text(schema.pattern)
  if (schema.type === "number" || schema.type === "integer") return schema.minimum ?? 0
  if (schema.type === "boolean") return false
  return {}
}

function text(pattern?: string) {
  if (!pattern) return "x"
  if (pattern.startsWith("^rpc")) return "rpc.x"
  const prefix = pattern.match(/^\^([a-z]+_?)(?:$|[^a-z_{[(])/)
  if (prefix) return prefix[1]!.endsWith("_") ? `${prefix[1]}x` : `${prefix[1]}_x`
  if (pattern.startsWith("^#")) return "#000000"
  if (pattern.includes("%")) return "50%"
  if (pattern.includes("\\d{4}")) return "2026-01"
  if (pattern.includes("{64}")) return "0".repeat(64)
  if (pattern.includes("(?:ms|s|m|h|d)")) return "1s"
  if (pattern.includes("[Ee]") && pattern.includes(":")) return "0:0"
  if (pattern.includes("[Ee]")) return "0"
  if (pattern.includes("\\/")) return "a/b"
  if (pattern.includes("[A-Za-z0-9+/]")) return ""
  return "a"
}

type Json = null | boolean | number | string | Json[] | { [key: string]: Json }

// Objects merge, everything else replaces, and so does an object of another union branch (`type`).
function merge(base: unknown, patch: unknown): unknown {
  if (!isObject(base) || !isObject(patch)) return patch
  if ("type" in patch && patch.type !== base.type) return patch
  const next: Record<string, unknown> = { ...base }
  for (const [key, value] of Object.entries(patch)) next[key] = key in base ? merge(base[key], value) : value
  return next
}

function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value)
}

// The loaded state, as the scripted server answers it.
const tokens = { input: 1, output: 1, reasoning: 0, cache: { read: 0, write: 0 } }
const sessionInfo = (id: string, extra: Record<string, unknown> = {}) => ({
  id,
  projectID: "project",
  agent: "build",
  model: { providerID: "p", id: "m" },
  title: `Title ${id}`,
  cost: 0.5,
  tokens,
  time: { created: 1, updated: 2 },
  location,
  ...extra,
})
const messages: SessionMessageInfo[] = [
  { id: "msg_0001", type: "user", text: "hello", time: { created: 10 } },
  {
    id: "msg_0002",
    type: "assistant",
    agent: "build",
    model: { providerID: "p", id: "m" },
    content: [{ type: "text", text: "done" }],
    time: { created: 11, complet"#;

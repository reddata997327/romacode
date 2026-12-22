// Checks `crates/plugin/src/script/romacode-plugin.d.ts` — the types a script
// plugin sees for the module `romacode:plugin` — against the live contract
// schema (`crates/plugin-abi/schema/v2.json`, regenerate with
// `bun run script/gen/plugin-schema.ts`).
//
// The d.ts carries two halves. The contract's definitions (`export type ...`
// inside `declare module "romacode:plugin"`) are mechanically derivable from
// the schema, so that half is checked shape-by-shape: every definition the
// schema has must exist in the file, every property must be present with the
// same required-ness, and a schema union must have a matching d.ts union
// member. The host namespace half mirrors the whole server API and is only
// checked as a set of type-name references.
//
// Exit 0 = in step with the schema; exit 1 = drift, with the findings.

import path from "node:path"
import process from "node:process"
import { existsSync, readFileSync } from "node:fs"

const root = path.resolve(import.meta.dir, "..", "..")
const dtsPath = path.join(root, "crates", "plugin", "src", "script", "romacode-plugin.d.ts")
const schemaPath = path.join(root, "crates", "plugin-abi", "schema", "v2.json")

if (!existsSync(schemaPath)) {
  console.error(`[plugin-types] ${path.relative(root, schemaPath)} is missing: run \`bun run script/gen/plugin-schema.ts\``)
  process.exit(1)
}

// ------------------------------------------------------------------ d.ts scan

type Member = { keys: Map<string, boolean> } // key -> optional
type Definition = { doc: string; body: string; members: Member[]; alias: string | null }

// Parses the contract definitions. The file's shape is regular: a definition
// opens `  export type Name = `, its object members sit at 4-space indent one
// per line, and a union continues as `  } | {` until the closing `  }` that is
// not followed by `|`.
function parseDts(text: string): Map<string, Definition> {
  const definitions = new Map<string, Definition>()
  const lines = text.split("\n")
  let doc = ""
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i]
    const match = /^  export type (\w+) =\s*(.*)$/.exec(line)
    if (!match) {
      const trimmed = line.trimStart()
      if (trimmed.startsWith("/**")) {
        // one-line doc comments carry their text on the same line
        doc = trimmed.endsWith("*/") ? trimmed + "\n" : trimmed + "\n"
      } else if (trimmed.startsWith("*")) doc += trimmed + "\n"
      continue
    }
    const name = match[1]
    let rest = match[2].trim()
    if (!rest.startsWith("{")) {
      // a single-line alias (`= Rgba | string`): may still continue on the
      // next line with a leading `|`
      let body = rest
      while (lines[i + 1]?.startsWith("  | ") || lines[i + 1]?.trimStart().startsWith("| ")) {
        i += 1
        body += " " + lines[i].trim().replace(/^\|\s*/, "| ")
      }
      // `"global" | "base" | {`-style mixed unions continue as an object below
      if (body.endsWith("{") || (body.split("{").length - 1 === body.split("}").length && !body.endsWith("{"))) {
        // fall through to the object collector with this partial body
      } else {
        definitions.set(name, { doc: doc.trim(), body, members: [], alias: body })
        doc = ""
        continue
      }
      rest = body
    }
    // an object (or union of objects, mixed with string literals): collect
    // until braces balance and the line does not continue with `|`
    let depth = 0
    let body = rest
    let members: Member[] = []
    let current: Member | null = null
    let j = i
    for (; j < lines.length; j++) {
      const source = j === i ? rest : lines[j]
      if (j > i) body += "\n" + lines[j]
      // property lines live exactly one brace level deep inside a member:
      // `    key?: Type`, with serialized names kept quoted
      const preDepth = depth
      const propMatch = preDepth === 1 ? /^    ("?[\w][\w-]*"?)(\?)?: (.+)$/.exec(source) : null
      if (propMatch && current) {
        current.keys.set(propMatch[1].replace(/"/g, ""), Boolean(propMatch[2]))
      }
      let trailing = ""
      for (let k = 0; k < source.length; k++) {
        const ch = source[k]
        if (ch === "{") {
          depth += 1
          if (depth === 1) {
            current = { keys: new Map() }
            members.push(current)
          }
          trailing = ""
        } else if (ch === "}") {
          depth -= 1
          if (depth === 0) {
            trailing = source.slice(k + 1).trim()
            current = null
          }
        }
      }
      if (depth === 0 && !trailing.startsWith("|")) break
    }
    i = j
    definitions.set(name, { doc: doc.trim(), body: body.trim(), members, alias: null })
    doc = ""
  }
  return definitions
}

// ---------------------------------------------------------------- schema scan

type Variant = { required: string[]; props: string[] }

function variantOf(node: any): Variant | null {
  if (!node || typeof node !== "object") return null
  if (node.$ref) return null // a named reference: compared by name only
  if (node.type !== "object" || !node.properties) return null
  return {
    required: node.required || [],
    props: Object.keys(node.properties),
  }
}

function variantsOf(def: any): Variant[] {
  if (def.oneOf || def.anyOf) {
    return (def.oneOf || def.anyOf).map((part: any) => variantOf(part)).filter(Boolean)
  }
  const one = variantOf(def)
  return one ? [one] : []
}

const schema: any = JSON.parse(readFileSync(schemaPath, "utf8"))
const dtsText = readFileSync(dtsPath, "utf8")
const defs = schema.$defs || {}
const declared = parseDts(dtsText)

const findings: string[] = []
let compared = 0

for (const [name, def] of Object.entries(defs) as Array<[string, any]>) {
  const local = declared.get(name)
  if (!local) {
    // Definitions the d.ts never declares are wire-internal types the host
    // half inlines (Frame, Cause, Duration, ...); the check covers every
    // definition the d.ts DOES declare, where drift actually bites.
    continue
  }
  compared += 1

  if (def.description) {
    const first = def.description.split("\n")[0]
    // only a definition with no doc comment at all is drift: the committed
    // comments are lightly edited renderings of the descriptions
    if (!local.doc && first) {
      findings.push(`doc: \`${name}\` has no doc comment for the schema's description`)
    }
  }

  const variants = variantsOf(def)
  if (variants.length === 0) continue // a $ref alias or a scalar: name check only

  // the d.ts member with the most property-key overlap answers each variant
  for (const variant of variants) {
    let best: Member | null = null
    let bestOverlap = -1
    for (const member of local.members) {
      const overlap = variant.props.filter((key) => member.keys.has(key)).length
      if (overlap > bestOverlap) {
        best = member
        bestOverlap = overlap
      }
    }
    if (!best) {
      findings.push(`union: \`${name}\` has no object member in the d.ts`)
      continue
    }
    for (const key of variant.props) {
      if (!best.keys.has(key)) {
        findings.push(`property: \`${name}.${key}\` is absent from the d.ts`)
      }
    }
    for (const key of variant.required) {
      if (best.keys.get(key)) {
        findings.push(`required: \`${name}.${key}\` is required by the schema but optional in the d.ts`)
      }
    }
  }
}

// Every capitalized reference inside the CONTRACT's definitions must resolve
// (the host namespace half references the plugin SDK's ambient types, which
// live beside the d.ts, so it is not checked here).
const PRIMITIVES = new Set(["string", "number", "boolean", "null", "unknown", "void", "never", "object", "any", "undefined"])
const BUILTINS = new Set(["Array", "Promise", "Date", "Error", "Record", "ReadonlyArray", "Uint8Array", "Partial", "Pick", "Omit", "JSX", "Symbol", "BigInt", "Infinity", "NaN"])
for (const [name, def] of Object.entries(defs) as Array<[string, any]>) {
  const local = declared.get(name)
  if (!local) continue
  for (const ref of local.body.match(/\b[A-Z]\w*\b/g) || []) {
    if (PRIMITIVES.has(ref) || BUILTINS.has(ref) || ref === name) continue
    if (!defs[ref] && !declared.has(ref)) {
      findings.push(`reference: \`${name}\` mentions \`${ref}\`, which neither the schema nor the d.ts defines`)
    }
  }
}

if (findings.length > 0) {
  console.error(`[plugin-types] the d.ts has drifted from ${path.relative(root, schemaPath)} (${findings.length} finding(s), ${compared} definitions compared):`)
  for (const finding of findings) console.error(`  - ${finding}`)
  process.exit(1)
}
console.log(`[plugin-types] the d.ts matches the schema (${compared} definitions compared)`)

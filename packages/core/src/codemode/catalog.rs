//! Rust counterpart of the TypeScript module `romacode/packages/core/src/codemode/catalog.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tool {
    pub type: String /* "tool" */,
    pub name: String,
    pub description: String,
    pub signature: String,
    pub pinned: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Namespace {
    pub type: String /* "namespace" */,
    pub name: String,
    pub description: Option<String>,
    pub tools: String /* ReadonlyArray<Tool | Namespace> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Inventory {
    pub tools: String /* ReadonlyArray<Tool | Namespace> */,
}
pub type Listing = String /* typeof Listing.Type */; // original: type Listing = typeof Listing.Type
pub type NamespaceSummary = String /* typeof NamespaceSummary.Type */; // original: type NamespaceSummary = typeof NamespaceSummary.Type
pub const Summary_SOURCE: &str = r#"Schema.Struct({
  total: Schema.Number,
  namespaces: Schema.Array(NamespaceSummary),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Summary = String /* typeof Summary.Type */; // original: type Summary = typeof Summary.Type
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    pub budget: Option<f64>,
}
// Original TypeScript signature (returns Summary).
pub fn summarize(_inventory: Inventory, _options: String /* Options = {} */) {
    // const budget = options.budget ?? INLINE_BUDGET
    //   const flattened = flatten(inventory.tools)
    //   const namespaces = [...Map.groupBy(flattened.tools, (tool) => tool.path.split(".", 1)[0] ?? tool.path)]
    //     .sort(([left], [right]) => {
    //       if (left < right) return -1
    //       if (left > right) return 1
    //       return 0
    //     })
    //     .map(([name, namespaceEntries]) => {
    //       const description = flattened.namespaces.get(name)?.description
    //       const sorted = namespaceEntries.toSorted((left, right) => {
    //         if (left.path < right.path) return -1
    //         if (left.path > right.path) return 1
    //         return 0
    //       })
    //       return {
    //         name,
    //         ...(description === undefined ? {} : { description }),
    //         tools: sorted.map((entry) => entry.path),
    //         selectionOrder: sorted.filter((entry) => !entry.tool.pinned),
    //         selectedListings: sorted.filter((entry) => entry.tool.pinned).map(listing),
    //         selectionIndex: 0,
    //       }
    //     })
    //
    //   const active = new Set(namespaces)
    //   // TODO: Bound namespace discovery once large namespace inventories and descriptions can no longer stay inline.
    //   let remaining =
    //     budget -
    //     namespaces.reduce(
    //       (total, namespace) =>
    //         total +
    //         cost(
    //           namespaceLine({
    //             name: namespace.name,
    //             ...(namespace.description === undefined ? {} : { description: namespace.description }),
    //             tools: namespace.tools,
    //             entries: [],
    //           }),
    //         ),
    //       0,
    //     ) -
    //     namespaces
    //       .flatMap((namespace) => namespace.selectedListings)
    //       .reduce((total, listing) => total + cost(listing.line), 0)
    //   while (remaining > 0 && active.size > 0) {
    //     for (const namespace of active) {
    //       if (remaining <= 0) break
    //       const entry = namespace.selectionOrder[namespace.selectionIndex]
    //       if (!entry) {
    //         active.delete(namespace)
    //         continue
    //       }
    //       namespace.selectionIndex += 1
    //       if (namespace.selectionIndex === namespace.selectionOrder.length) active.delete(namespace)
    //       const suffix = unpinnedSuffix(entry.tool.description)
    //       if (cost(`  - ${suffix}`) > remaining) continue
    //       const candidate = { path: entry.path, line: `  - ${entry.tool.signature}${suffix}` }
    //       const candidateCost = cost(candidate.line)
    //       if (candidateCost > remaining) continue
    // // ... (truncated 14 lines)
}
pub fn lookup(_inventory: Inventory) {
    // const tools = new Map(flatten(inventory.tools).tools.map((entry) => [entry.path, entry]))
    //   return (path: string) => {
    //     const entry = tools.get(path)
    //     return entry === undefined ? undefined : listing(entry)
    //   }
}
pub fn namespaceLine(_namespace: NamespaceSummary, _shown___namespace_entries_length: String) {
    // const count = namespace.tools.length === 1 ? "1 tool" : `${namespace.tools.length} tools`
    //   const label =
    //     shown === namespace.tools.length ? count : shown === 0 ? `${count}, none shown` : `${count}, ${shown} shown`
    //   return `- ${namespace.name} (${label})${namespace.description === undefined ? "" : ` // ${namespace.description}`}`
}
pub fn cost(_text: String) {
    // return Math.round(text.length / CHARACTERS_PER_TOKEN)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const Listing = Schema.Struct({
  path: Schema.String,
  line: Schema.String,
})
const NamespaceSummary = Schema.Struct({
  name: Schema.String,
  description: Schema.optionalKey(Schema.String),
  /** Every tool's path, so an update can tell a new tool from one that was not shown. */
  tools: Schema.Array(Schema.String),
  entries: Schema.Array(Listing),
})
const DESCRIPTION_LIMIT = 2_000
const CHARACTERS_PER_TOKEN = 4
const INLINE_BUDGET = 2_000

// Keep every namespace visible, then select full listings one per namespace per round, in path order, skipping
// candidates that exceed the remaining inline budget until the budget is exhausted or no candidates remain.


/** Looks up any tool's listing as the catalog would show it. */


function listing(entry: { readonly path: string; readonly tool: Tool }) {
  if (entry.tool.pinned) {
    const [first = "", ...rest] = entry.tool.description.trim().split("\n")
    const suffix = first.length === 0 ? "" : ` // ${first.trimEnd()}`
    const continuation = rest.map((line) => `    // ${line}`.trimEnd())
    return { path: entry.path, line: [`  - ${entry.tool.signature}${suffix}`, ...continuation].join("\n") }
  }
  return { path: entry.path, line: `  - ${entry.tool.signature}${unpinnedSuffix(entry.tool.description)}` }
}

function unpinnedSuffix(description: string) {
  const firstLine = description.split("\n", 1)[0]?.trim() ?? ""
  const text = firstLine.length > DESCRIPTION_LIMIT ? firstLine.slice(0, DESCRIPTION_LIMIT - 3) + "..." : firstLine
  return text.length === 0 ? "" : ` // ${text}`
}

function flatten(entries: ReadonlyArray<Tool | Namespace>, path: ReadonlyArray<string> = []) {
  const tools: Array<{ readonly path: string; readonly tool: Tool }> = []
  const namespaces = new Map<string, Namespace>()
  for (const entry of entries) {
    if (entry.type === "tool") {
      tools.push({ path: [...path, entry.name].join("."), tool: entry })
      continue
    }
    const next = [...path, entry.name]
    namespaces.set(next.join("."), entry)
    const nested = flatten(entry.tools, next)
    tools.push(...nested.tools)
    for (const [name, namespace] of nested.namespaces) namespaces.set(name, namespace)
  }
  return { tools, namespaces }
}"#;

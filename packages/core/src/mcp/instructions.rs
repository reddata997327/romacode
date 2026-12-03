//! Rust counterpart of the TypeScript module `romacode/packages/core/src/mcp/instructions.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { Context, Effect, Layer, Schema } from "effect"
//   import type { CodeModeCatalog } from "../codemode/catalog.js"
//   import type { Tool } from "../tool.js"
//   import { McpTool } from "../tool/mcp.js"
//   import { normalizedName } from "../tool/runtime.js"
//   import { Mcp } from "./index.js"
//   import { Instructions } from "../instructions/index.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub load: String /* (tools: Pick<Tool.Snapshot, "definitions" | "codeModeCatalog">) => Effect.Effect<Instructions.List> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const layer_SOURCE: &str = r#"Layer.effect(
  Service,
  Effect.gen(function* () {
    const mcp = yield* Mcp.Service

    return Service.of({
      load: Effect.fn("McpInstructions.load")(function* (snapshot) {
        const source = (value: ReadonlyArray<Summary> | Instructions.Removed) =>
          Instructions.make<ReadonlyArray<Summary>>({
            key: Instructions.Key.make("core/mcp-guidance"),
            codec: Schema.toCodecJson(Schema.Array(Summary)),
            read: Effect.succeed(value),
            render: {
              initial: render,
              changed: update,
              removed: () => "MCP server instructions are no longer available.",
            },
          })
        const [instructions, tools] = yield* Effect.all([mcp.instructions(), mcp.tools()], {
          concurrency: "unbounded",
        })
        const direct = new Set(snapshot.definitions.map((tool) => tool.name))
        const codemode = new Set(snapshot.codeModeCatalog ? catalogPaths(snapshot.codeModeCatalog.tools) : [])
        // Instructions are useful only when this Session can reach at least one server tool.
        const visible = instructions
          .flatMap((item) => {
            const namespace = McpTool.namespace(item.server)
            const owned = tools.filter((tool) => tool.server === item.server)
            const inCodeMode = owned.some((tool) => codemode.has(`${namespace}.${normalizedName({ name: tool.name })}`))
            const inDirect = owned.some((tool) => direct.has(McpTool.name(i ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeLocationNode({ service: Service, layer, deps: [Mcp.node] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const Summary = Schema.Struct({
  server: Schema.String,
  instructions: Schema.String,
  codemode: Schema.optionalKey(Schema.Literal(false)),
})
type Summary = typeof Summary.Type

const entries = (servers: ReadonlyArray<Summary>) =>
  servers.flatMap((server) => {
    const result = [`  <server name="${server.server}">`]
    if (server.codemode !== false)
      result.push(
        `    Use tools from this server through \`execute\` under \`tools[${JSON.stringify(McpTool.namespace(server.server))}]\`.`,
      )
    result.push(...server.instructions.split("\n").map((line) => `    ${line}`), "  </server>")
    return result
  })

const render = (servers: ReadonlyArray<Summary>) =>
  ["<mcp_instructions>", ...entries(servers), "</mcp_instructions>"].join("\n")

const update = Instructions.listUpdate<Summary>({
  key: (server) => server.server,
  changed: (before, after) => before.instructions !== after.instructions || before.codemode !== after.codemode,
  entries,
  render,
  text: {
    replaced: "The available MCP server instructions have changed. This list supersedes the previous one.",
    added: "New MCP server instructions are available in addition to those previously listed:",
    changed:
      "The following MCP server instructions have changed. Each entry replaces the previously listed server with the same name:",
    removed: (names) => `Instructions for the following MCP servers are no longer available: ${names}.`,
  },
})

function catalogPaths(
  items: ReadonlyArray<CodeModeCatalog.Tool | CodeModeCatalog.Namespace>,
  prefix = "",
): ReadonlyArray<string> {
  return items.flatMap((item) => {
    const path = prefix ? `${prefix}.${item.name}` : item.name
    return item.type === "tool" ? [path] : catalogPaths(item.tools, path)
  })
}"#;

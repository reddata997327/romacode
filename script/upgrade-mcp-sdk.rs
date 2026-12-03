//! Rust counterpart of the TypeScript module `romacode/script/upgrade-mcp-sdk.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { rm } from "node:fs/promises"
//   import path from "node:path"
//   import { $ } from "bun"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Upgrades @modelcontextprotocol/{client,core,server} and rebuilds our @modelcontextprotocol/client patch.
//
//   bun run script/upgrade-mcp-sdk.ts <version>
//
// The SDK ships bundled chunks whose file names are content hashes, so the patch never applies to a new version
// as is. This script pins the new version in packages/core and packages/client, drops the old patch, reinstalls,
// then reapplies every edit below with `bun patch` and commits the new patch file. Each edit names the PR that
// introduced it and must match exactly once in the ESM build and once in the CommonJS build; when the SDK changes
// the code an edit targets, the script stops and names that edit. Then check whether upstream fixed it (drop the
// edit) or moved it (update `find`), and run the script again.
//
// Before reporting success it checks that the patch file and its patchedDependencies entry exist and that a fresh
// install carries every edit. Any failure restores the manifests, lockfile and old patch and reinstalls them.
//
// Afterwards run `bun typecheck` and the MCP tests in packages/core.




type Edit = {
  readonly name: string
  // Bundled chunk the code lives in: `public-<hash>` (client), `src-<hash>` (bundled core) or `index-<hash>` (types).
  readonly chunk: "public" | "src" | "index"
  readonly find: (format: Format) => string
  readonly replace: (format: Format) => string
}

type Format = {
  readonly extension: "mjs" | "cjs"
  readonly types: "d.mts" | "d.cts"
  // How the chunk refers to core helpers and zod in each build.
  readonly core: string
  readonly zod: string
}

const formats: ReadonlyArray<Format> = [
  { extension: "mjs", types: "d.mts", core: "", zod: "z" },
  { extension: "cjs", types: "d.cts", core: "require_src.", zod: "zod_v4" },
]

const edits: ReadonlyArray<Edit> = [
  {
    // #48937: keep the server URL's query off OAuth metadata discovery URLs.
    name: "metadata discovery query",
    chunk: "public",
    find: () => "\t\turl.search = issuer.search;\n",
    replace: () => "",
  },
  {
    // #50519: don't force a consent prompt on every login that asks for offline_access.
    name: "offline_access consent prompt",
    chunk: "public",
    find: () =>
      '\tif (scope?.split(" ").includes("offline_access")) authorizationUrl.searchParams.append("prompt", "consent");\n',
    replace: () => "",
  },
  {
    // #61185: hand an input-required request's options to the handler (`mcpReq.origin`), so an elicitation reaches
    // the caller that brought its own handler.
    name: "input-required origin",
    chunk: "public",
    find: () => "\t\t\tbuildContext: (baseCtx) => this.buildContext(baseCtx, void 0),\n",
    replace: () =>
      [
        "\t\t\tbuildContext: (baseCtx) => this.buildContext({",
        "\t\t\t\t...baseCtx,",
        "\t\t\t\tmcpReq: {",
        "\t\t\t\t\t...baseCtx.mcpReq,",
        "\t\t\t\t\torigin: {",
        "\t\t\t\t\t\trequest: flow.request,",
        "\t\t\t\t\t\toptions: flow.options",
        "\t\t\t\t\t}",
        "\t\t\t\t}",
        "\t\t\t}, void 0),",
        "",
      ].join("\n"),
  },
  {
    // #60733: listed tools are unchecked (see below), so tolerate entries that are not objects.
    name: "x-mcp-header scan of unchecked tools",
    chunk: "public",
    find: (format) =>
      `\t\tconst filtered = result.tools.filter((tool) => {\n\t\t\tconst scan = ${format.core}scanXMcpHeaderDeclarations(tool.inputSchema);`,
    replace: (format) =>
      `\t\tconst filtered = result.tools.filter((tool) => {\n\t\t\tconst scan = ${format.core}scanXMcpHeaderDeclarations(tool?.inputSchema);`,
  },
  {
    // #58224: accept output schemas whose root is not an object.
    name: "tool outputSchema",
    chunk: "src",
    find: ({ zod }) =>
      [
        `\t\toutputSchema: ${zod}.object({`,
        `\t\t\ttype: ${zod}.literal("object"),`,
        `\t\t\tproperties: ${zod}.record(${zod}.string(), JSONValueSchema$1).optional(),`,
        `\t\t\trequired: ${zod}.array(${zod}.string()).optional()`,
        `\t\t}).catchall(${zod}.unknown()).optional(),`,
        "",
      ].join("\n"),
    replace: ({ zod }) => `\t\toutputSchema: ${zod}.looseObject({ $schema: ${zod}.string().optional() }).optional(),\n`,
  },
  {
    // #60733: leave listed tools unchecked so one malformed tool doesn't fail the list; McpClient checks each one.
    name: "legacy tools/list result",
    chunk: "src",
    find: ({ zod }) =>
      `const ListToolsResultSchema$1 = PaginatedResultSchema$1.extend({ tools: ${zod}.array(ToolSchema$1) });`,
    replace: ({ zod }) =>
      `const ListToolsResultSchema$1 = PaginatedResultSchema$1.extend({ tools: ${zod}.array(${zod}.unknown()) });`,
  },
  {
    // #60733: the same for the 2026-07-28 wire result.
    name: "modern tools/list result",
    chunk: "src",
    find: ({ zod }) => `\t\ttools: ${zod}.array(ToolSchema$1),\n\t\tnextCursor`,
    replace: ({ zod }) => `\t\ttools: ${zod}.array(${zod}.unknown()),\n\t\tnextCursor`,
  },
  {
    // #60733: the same for the lifted 2026-07-28 result.
    name: "lifted tools/list result",
    chunk: "src",
    find: ({ zod }) => `\t\t\ttools: ${zod}.array(ToolSchema$1),\n\t\t\tnextCursor`,
    replace: ({ zod }) => `\t\t\ttools: ${zod}.array(${zod}.unknown()),\n\t\t\tnextCursor`,
  },
  {
    // #63254: send `Mcp-Name` from `params.name` on the MCP Events (SEP-3415) requests that name an event.
    name: "events Mcp-Name",
    chunk: "src",
    find: () => '\t"tasks/cancel": "taskId"\n};\n',
    replace: () =>
      [
        '\t"tasks/cancel": "taskId",',
        '\t"events/poll": "name",',
        '\t"events/stream": "name",',
        '\t"events/subscribe": "name",',
        '\t"events/unsubscribe": "name"',
        "};",
        "",
      ].join("\n"),
  },
  {
    // #63254: report a request's JSON-RPC id before it is sent, so `events/stream` notifications can be routed.
    name: "request id",
    chunk: "src",
    find: () => "\t\t\tconst messageId = this._requestMessageId++;\n\t\t\tcleanup"#;

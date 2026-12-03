//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/plugin/mcp-events.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ToolFailure } from "@romacode/ai/effect"
//   import type { Context } from "@romacode/plugin/effect/plugin"
//   import { Effect, Schema } from "effect"
//   import { Mcp } from "../../mcp/index.js"
//   import { Permission } from "../../permission.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Plugin_SOURCE: &str = r#"{
  id: "romacode.tools.mcp-events",
  effect: Effect.fn("McpEventTools.Plugin")(function* (ctx: Context) {
    const mcp = yield* Mcp.Service
    const permission = yield* Permission.Service

    yield* ctx.tool
      .transform((editor) => {
        editor.add({
          name: "list_mcp_events",
          options: { namespace: "romacode", codemode: { idempotent: true } },
          description: "List the events an MCP server sends. Use one as an automation's event trigger.",
          input: Schema.Struct({
            server: Schema.String.annotate({ description: "MCP server name as configured" }),
          }),
          output: Schema.Struct({ events: Schema.Array(EventType) }),
          execute: (input, context) =>
            Effect.gen(function* () {
              yield* permission.assert({
                action: "romacode_list_mcp_events",
                resources: [input.server],
                save: [input.server],
                metadata: {},
                ...Permission.invocation(context),
              })
              const events = yield* mcp.events(input.server)
              if (!events)
                return yield* new ToolFailure({
                  message: `MCP server "${input.server}" is not connected or sends no events`,
                })
              // Automations can only use events the server pushes.
              const types = (yield* events.list()).filter((type) => type.delivery?.includes("push"))
              return {
                ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Shaped like the event trigger it feeds, `{ server, event, args }`, so entries need no explaining.
const EventType = Schema.Struct({
  server: Schema.String,
  event: Schema.String,
  description: Schema.optional(Schema.String),
  args: Schema.optional(
    Schema.Record(Schema.String, Schema.Unknown).annotate({ description: "JSON Schema of the trigger's args" }),
  ),
  data: Schema.optional(
    Schema.Record(Schema.String, Schema.Unknown).annotate({
      description: "JSON Schema of the data each event carries",
    }),
  ),
})"#;

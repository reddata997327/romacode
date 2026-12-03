//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/plugin/websearch.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Context } from "@romacode/plugin/effect/plugin"
//   import { ToolFailure } from "@romacode/ai/effect"
//   import { Effect, Schema, Semaphore } from "effect"
//   import { HttpClientError } from "effect/http"
//   import { Flag } from "../../flag.js"
//   import { Form } from "../../form.js"
//   import { Permission } from "../../permission.js"
//   import { WebSearch } from "../../websearch.js"
//   import { WebSearchMcp } from "../../plugin/websearch/mcp.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const name: &str = "websearch";
pub const NO_RESULTS: &str = "No search results found. Please try a different query.";
pub const description: &str = "Search the web using the user's selected search integration. Use this for current information beyond knowledge cutoff.\n\nThe current year is ${new Date().getFullYear()}. Use this year when searching for recent information or current events.";
pub const Input_SOURCE: &str = r#"Schema.Struct({
  query: Schema.String.annotate({ description: "Websearch query" }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Plugin_SOURCE: &str = r#"{
  id: "romacode.tool.websearch",
  effect: Effect.fn("WebSearchTool.Plugin")(function* (ctx: Context) {
    const permission = yield* Permission.Service
    const forms = yield* Form.Service
    const websearch = yield* WebSearch.Service
    const flags = yield* Flag.Service

    yield* ctx.tool
      .transform((editor) =>
        editor.add({
          name,
          // Pinned so quick questions call it without searching the catalog first.
          options: flags.current().full_codemode.enabled
            ? { codemode: { pinned: true, idempotent: true } }
            : { codemode: false },
          description,
          input: Input,
          output: Output,
          execute: (input, context) =>
            Effect.gen(function* () {
              yield* permission.assert({
                action: name,
                resources: [input.query],
                save: ["*"],
                metadata: input,
                ...Permission.invocation(context),
              })
              const search = (providerID?: WebSearch.ID) =>
                websearch.query(
                  { ...input, providerID },
                  {
                    sessionID: context.sessionID,
                    onProvider: (provider) => context.progress({ provider: provider.id }),
                  },
                )
              const result = yield* search().pipe(
                Effect.catchTag("WebSearch.ProviderRequired", () => {
                  return providerSelectionLoc ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const providerSelectionLock = Semaphore.makeUnsafe(1)
const httpErrors = new Map([
  [429, "Web search rate limited (HTTP 429)"],
  [401, "Web search authentication failed (HTTP 401)"],
])

const Output = Schema.Array(
  Schema.Struct({
    url: WebSearch.Result.fields.url,
    title: WebSearch.Result.fields.title,
    published: WebSearch.Result.fields.time.fields.published,
    content: WebSearch.Result.fields.content,
  }),
)"#;

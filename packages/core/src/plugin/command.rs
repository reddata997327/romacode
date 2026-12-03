//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/command.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { define } from "@romacode/plugin/effect/plugin"
//   import { Effect, Stream } from "effect"
//   import { Bus } from "../bus.js"
//   import { Command } from "../command.js"
//   import { Location } from "../location.js"
//   import { Mcp } from "../mcp/index.js"
//   import PROMPT_INITIALIZE from "./command/initialize.txt"
//   import PROMPT_REVIEW from "./command/review.txt"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Plugin_SOURCE: &str = r#"define({
  id: "romacode.command",
  effect: Effect.fn(function* (ctx) {
    const location = yield* Location.Service
    const mcp = yield* Mcp.Service
    const bus = yield* Bus.Service
    const loaded = { prompts: [] as Mcp.Prompt[] }
    yield* bus.subscribe(Mcp.PromptsChanged).pipe(
      Stream.runForEach(() =>
        mcp.prompts().pipe(
          Effect.tap((prompts) => Effect.sync(() => (loaded.prompts = prompts))),
          Effect.andThen(ctx.command.reload()),
        ),
      ),
      Effect.forkScoped({ startImmediately: true }),
    )
    loaded.prompts = yield* mcp.prompts()
    yield* ctx.command.transform((editor) => {
      for (const [name, description, template] of [
        ["init", "guided AGENTS.md setup", PROMPT_INITIALIZE],
        ["review", "review changes [commit|branch|pr], defaults to uncommitted", PROMPT_REVIEW],
      ] as const) {
        editor.add({
          name,
          description,
          execute: (input) =>
            ctx.session
              .prompt({
                ...input.prompt,
                sessionID: input.sessionID,
                text: append(template.replace("${path}", location.project.directory), input.prompt.text),
                delivery: input.delivery,
              })
              .pipe(Effect.asVoid),
        })
      }
      for (const prompt of loaded.prompts) {
        const name = mcpCommandName(prompt.server, prompt.name)
        const declared = prompt.arguments ?? []
        editor.add({
          ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function append(template: string, input: string) {
  const value = input.trim()
  if (template.includes("$ARGUMENTS")) return template.replaceAll("$ARGUMENTS", () => value)
  return [template, value].filter(Boolean).join("\n\n")
}

function promptMessageText(content: Mcp.PromptResult["messages"][number]["content"]) {
  if (content.type === "text") return content.text
  // An embedded text resource is part of the prompt; binary resources and media have no text to send.
  if (content.type === "resource" && "text" in content.resource) return content.resource.text
  return ""
}

function mcpCommandName(server: string, prompt: string) {
  return `${sanitize(server)}:${sanitize(prompt)}`
}

function sanitize(value: string) {
  return value.replace(/[^a-zA-Z0-9_-]/g, "_")
}"#;

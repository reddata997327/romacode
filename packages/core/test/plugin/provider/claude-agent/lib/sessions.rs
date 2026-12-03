//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/provider/claude-agent/lib/sessions.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { LanguageModelV3Prompt, LanguageModelV3StreamPart } from "@ai-sdk/provider"
//   import type { SessionRequestKind } from "@romacode/plugin/effect/session"
//   import { Effect } from "effect"
//   import { ClaudeAccounts } from "@romacode/core/plugin/provider/claude-agent/claude/accounts"
//   import { ClaudeQueryOptions } from "@romacode/core/plugin/provider/claude-agent/claude/query-options"
//   import { ClaudeSessions } from "@romacode/core/plugin/provider/claude-agent/claude/sessions"
//   import { ClaudeStatus } from "@romacode/core/plugin/provider/claude-agent/claude/status"
//   import { ClaudeAgentLanguageModel } from "@romacode/core/plugin/provider/claude-agent/language-model/claude-agent-language-model"
//   import { RequestKind } from "@romacode/core/plugin/provider/claude-agent/language-model/request-kind"
//   import type { SessionRecord } from "@romacode/core/plugin/provider/claude-agent/sync/record"
//   import { FakeClaude } from "./fake-claude"
//   import { FakeIO } from "./fake-io"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn storage() {
    // const data = new Map<string, unknown>()
    //   return {
    //     data,
    //     get: (key: string) => Effect.sync(() => data.get(key)),
    //     set: (key: string, value: SessionRecord.Record | string) =>
    //       Effect.sync(() => {
    //         data.set(key, value)
    //       }),
    //     remove: (key: string) =>
    //       Effect.sync(() => {
    //         data.delete(key)
    //       }),
    //     scan: (options: { readonly prefix: string }) =>
    //       Effect.sync(() => ({
    //         entries: [...data.keys()].filter((key) => key.startsWith(options.prefix)).map((key) => ({ key })),
    //       })),
    //   }
}
// Original TypeScript signature (returns LanguageModelV3Prompt).
pub fn prompt(_text: String) {
    // return [
    //     { role: "system", content: "You are a concise test assistant." },
    //     { role: "user", content: [{ type: "text", text }] },
    //   ]
}
// Original TypeScript signature (returns LanguageModelV3Prompt).
pub fn followup(_text____What_was_the_marker__Reply_only_with_it__: String) {
    // return [
    //     ...prompt("Remember the marker COPPER-OTTER. Reply only with that marker."),
    //     { role: "assistant", content: [{ type: "text", text: "COPPER-OTTER" }] },
    //     { role: "user", content: [{ type: "text", text }] },
    //   ]
}
pub const model_SOURCE: &str = r#"(sessions: ClaudeSessions.Interface, settings?: Record<string, unknown>) =>
  build((request) => sessions.run(request), settings)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const rotating_SOURCE: &str = r#"(accounts: ClaudeAccounts.Interface, settings?: Record<string, unknown>) => {
  const configDirs = ClaudeQueryOptions.configDirs(settings?.configDir)
  return build((request) => accounts.run(request, configDirs), settings)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const start_SOURCE: &str = r#"Effect.fn(function* (
  claude: FakeClaude.Fake,
  saved = storage(),
  settings?: Record<string, unknown>,
) {
  const registry = ClaudeSessions.registry()
  yield* Effect.addFinalizer(() => registry.close())
  const io = FakeIO.make({ claude })
  const input = {
    io,
    status: yield* ClaudeStatus.make(
      io,
      () => Effect.succeed(ClaudeQueryOptions.connectionEnv({ settings })),
      () => Effect.succeed(ClaudeQueryOptions.configDirs(settings?.configDir)),
    ),
    storage: saved,
    directory: "/tmp/romacode",
  }
  const sessions = yield* registry.attach(input)
  const accounts = ClaudeAccounts.make({ sessions, storage: saved })
  return { registry, input, sessions, accounts, model: yield* rotating(accounts, settings), storage: saved }
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn stream(_model: String /* ClaudeAgentLanguageModel.Model */, _prompt: LanguageModelV3Prompt, _sessionID____session_a_: String, _kind: String /* SessionRequestKind = "primary" */) {
    // return Effect.promise(() =>
    //     model.doStream({ prompt, headers: { [RequestKind.SESSION_HEADER]: sessionID, [RequestKind.HEADER]: kind } }),
    //   )
}
// Original TypeScript signature (async in the original).
pub fn collect(_stream: String /* ReadableStream<LanguageModelV3StreamPart> */) {
    // const parts: LanguageModelV3StreamPart[] = []
    //   for await (const part of stream) parts.push(part)
    //   return parts
}
pub fn text(_parts: Vec<String /* readonly LanguageModelV3StreamPart */>) {
    // return parts
    //     .filter((part) => part.type === "text-delta")
    //     .map((part) => part.delta)
    //     .join("")
}
pub const reply_SOURCE: &str = r#"Effect.fn(function* (
  model: ClaudeAgentLanguageModel.Model,
  prompt: LanguageModelV3Prompt,
  sessionID = "session-a",
  kind: SessionRequestKind = "primary",
) {
  const result = yield* stream(model, prompt, sessionID, kind)
  return yield* Effect.tryPromise(() => collect(result.stream))
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const build = Effect.fn(function* (
  run: (request: ClaudeSessions.Request) => Effect.Effect<void, Error>,
  settings?: Record<string, unknown>,
) {
  const context = yield* Effect.context<never>()
  return new ClaudeAgentLanguageModel.Model(
    "haiku",
    { run: (request, signal) => Effect.runPromiseWith(context)(run(request), { signal }) },
    ClaudeQueryOptions.connectionEnv({ settings }),
  )
})"#;

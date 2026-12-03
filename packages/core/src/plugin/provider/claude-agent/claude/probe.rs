//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/claude-agent/claude/probe.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { AccountInfo, ModelInfo, Options, Query } from "@anthropic-ai/claude-agent-sdk"
//   import { Effect, Schema } from "effect"
//   import { ClaudeSDK } from "./sdk.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Model {
    pub contextWindow: Option<f64>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Result {
    pub version: String,
    pub account: AccountInfo,
    pub models: Vec<String /* readonly Model */>,
}
#[derive(Debug, Clone, Default)]
pub struct ProbeError {
}

impl ProbeError {
}
pub fn versionError(_version: String) {
    // if (version && atLeast(version, MINIMUM_VERSION)) return
    //   const message = version
    //     ? `Claude Code ${version} is too old; ${MINIMUM_VERSION} or later is required.`
    //     : "Claude Code did not report its version, so compatibility could not be checked."
    //   return new Error(`${message} Run \`claude update\`.`)
}
pub const run_SOURCE: &str = r#"Effect.fn("ClaudeProbe.run")(function* (options: Options) {
  const stop = Promise.withResolvers<void>()
  return yield* Effect.acquireUseRelease(
    Effect.tryPromise({
      try: async () => {
        const { query } = await ClaudeSDK.load()
        return query({ prompt: waitFor(stop.promise), options: { ...options, persistSession: false } })
      },
      catch: (cause) => new ProbeError({ cause }),
    }),
    (session) =>
      Effect.gen(function* () {
        const init = yield* Effect.tryPromise({
          try: () => session.initializationResult(),
          catch: (cause) => new ProbeError({ cause }),
        }).pipe(
          Effect.timeoutOrElse({
            duration: "30 seconds",
            orElse: () => Effect.fail(new ProbeError({ cause: new Error("claude did not start within 30 seconds") })),
          }),
        )
        // No prompt is sent here, so an old Claude Code can still list its models.
        // The version is checked when a chat starts, and that chat's error tells the user to update.
        const version = init.claude_code_version
        const models: Model[] = init.models.map((model) => ({ ...model }))
        if (version && atLeast(version, CONTEXT_DISCOVERY_VERSION)) yield* discoverContext(session, models)
        return { version, account: init.account, models } satisfies Result
      }),
    (session) =>
      Effect.sync(() => {
        stop.resolve()
        session.close()
      }),
  )
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn isLoggedIn(_account: AccountInfo) {
    // return account.tokenSource !== "none" || account.apiKeySource !== undefined
}
pub fn loginMessage(_configDir: String) {
    // if (!configDir) return "Claude Code is not logged in. Run `claude auth login` in a terminal."
    //   if (process.platform === "win32")
    //     return `Claude Code is not logged in. Run \`$env:CLAUDE_CONFIG_DIR = "${configDir}"; claude auth login\` in PowerShell.`
    //   return `Claude Code is not logged in. Run \`CLAUDE_CONFIG_DIR="${configDir}" claude auth login\` in a terminal.`
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#") {}

// Older binaries silently ignore verbatimPrompts and can interpret user text as Claude commands.
const MINIMUM_VERSION = "2.1.248"
// Older binaries do not support summary-only context usage. Their models keep the conservative fallback.
const CONTEXT_DISCOVERY_VERSION = "2.1.257"



// Compares release numbers like 2.1.248. A pre-release or build suffix is ignored.
function atLeast(version: string, minimum: string) {
  const parse = (value: string) => value.split(/[-+]/)[0].split(".").map(Number)
  const current = parse(version)
  const required = parse(minimum)
  const index = required.findIndex((part, position) => (current[position] ?? 0) !== part)
  return index === -1 || (current[index] ?? 0) > required[index]
}

// The input never sends a message, so no model call is made and no tokens are used.
// Sets each model's context window in place, so models discovered before a timeout keep theirs.
const discoverContext = Effect.fn("ClaudeProbe.discoverContext")(
  function* (session: Query, models: readonly Model[]) {
    for (const model of models) {
      if (model.value === "default") continue
      yield* Effect.tryPromise(async () => {
        await session.setModel(model.value)
        const usage = await session.getContextUsage({ detail: "summary" })
        // rawMaxTokens is capacity; maxTokens can reflect Claude's own compaction window.
        if (!Number.isSafeInteger(usage.rawMaxTokens) || usage.rawMaxTokens <= 0) {
          throw new Error("Claude Code did not report a valid context window")
        }
        model.contextWindow = usage.rawMaxTokens
      }).pipe(
        Effect.catch((error) =>
          Effect.logWarning("Claude Code context discovery failed", {
            model: model.value,
            cause: error.cause,
          }),
        ),
      )
    }
  },
  Effect.timeoutOrElse({
    duration: "30 seconds",
    // A stuck control must not become a login failure. Closing this query cancels the pending request.
    orElse: () =>
      Effect.logWarning("Claude Code context discovery timed out; undiscovered models use conservative limits"),
  }),
)





async function* waitFor(done: Promise<void>): AsyncGenerator<never> {
  await done
}"#;

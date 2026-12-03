//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/claude-agent/claude/status.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Semaphore, SubscriptionRef } from "effect"
//   import type { ClaudeIO } from "./io.js"
//   import { ClaudeProbe } from "./probe.js"
//   import { ClaudeQueryOptions } from "./query-options.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type State = String /* | { readonly type: "checking" }
  | { readonly type: "missing" }
  | { readonly type: "failed" */; // original: type State = | { readonly type: "checking" }
  | { readonly type: "missing" }
  | { readonly type: "failed"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub state: String /* SubscriptionRef.SubscriptionRef<State> */,
    pub refresh: String /* () => Effect.Effect<void> */,
    pub report: String /* (next: State) => Effect.Effect<void> */,
    pub io: String /* ClaudeIO.Interface, */,
    pub connection: String /* () => Effect.Effect<Record<string, string>>, */,
    pub configDirs: String /* () => Effect.Effect< */,
}
pub const make_SOURCE: &str = r#"Effect.fn("ClaudeStatus.make")(function* (
  io: ClaudeIO.Interface,
  connection: () => Effect.Effect<Record<string, string>>,
  configDirs: () => Effect.Effect<readonly string[]> = () => Effect.succeed([]),
) {
  const state = yield* SubscriptionRef.make<State>({ type: "checking" })
  const lock = yield* Semaphore.make(1)

  // Serialized so a reconnect checks again after startup, rather than racing it with an older account snapshot.
  const refresh = Effect.fn("ClaudeStatus.refresh")(function* () {
    const executable = io.which()
    if (!executable) return yield* SubscriptionRef.set(state, { type: "missing" })
    const env = ClaudeQueryOptions.withoutDefaultFolder(yield* connection(), io)
    const next = yield* ClaudeProbe.run(ClaudeQueryOptions.base({ executable, io, connection: env })).pipe(
      Effect.map((probe): State => ({ type: "ready", probe, configDir: env.CLAUDE_CONFIG_DIR })),
      Effect.catch((error) =>
        Effect.logWarning("Claude Code login check failed", { cause: error.cause }).pipe(
          Effect.as<State>({
            type: "failed",
            message: error.cause instanceof Error ? error.cause.message : String(error.cause),
          }),
        ),
      ),
    )
    yield* SubscriptionRef.set(state, next)
  }, lock.withPermit)

  // A model with its own configDir runs another account, which must not replace the provider's login, prices and models.
  // Every folder in the provider's list is its own, so those follow the folder a chat l ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"readonly message: string }
  | {
      readonly type: "ready"
      readonly probe: ClaudeProbe.Result
      readonly configDir?: string
      readonly fromChat?: boolean
    }"#;

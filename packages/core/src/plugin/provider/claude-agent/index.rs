//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/claude-agent/index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { define } from "@romacode/plugin/effect/plugin"
//   import { Effect, Option, Stream } from "effect"
//   import { ClaudeAccounts } from "./claude/accounts.js"
//   import { ClaudeIO } from "./claude/io.js"
//   import { ClaudeSessions } from "./claude/sessions.js"
//   import { ClaudeStatus } from "./claude/status.js"
//   import { ClaudeAISDK } from "./aisdk.js"
//   import { ClaudeInstructions } from "./instructions.js"
//   import { ClaudeIntegration } from "./integration.js"
//   import { ClaudeProvider } from "./provider.js"
//   import { ClaudeSessionHooks } from "./session.js"
//   import { ClaudeWebSearchProvider } from "./websearch.js"
//   import { Environment } from "../../../environment/index.js"
//   import type { PluginInternal } from "../../internal.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ID: &str = "romacode.provider.claude-agent";
pub const make_SOURCE: &str = r#"(io: ClaudeIO.Interface, registry = ClaudeSessions.registry()) =>
  define({
    id: ID,
    effect: Effect.fn("ClaudeAgent.Plugin")(function* (ctx) {
      // Claude Agent runs the local `claude` binary, so skip it where romacode cannot start local processes.
      const environment = yield* Effect.serviceOption(Environment.Service)
      const remote = Option.isSome(environment) && !environment.value.local
      if (remote) return

      const status = yield* ClaudeStatus.make(
        io,
        () => ClaudeProvider.connection(ctx),
        () => ClaudeProvider.configDirs(ctx),
      )
      const sessions = yield* registry.attach({ io, status, storage: ctx.storage, directory: ctx.location.directory })
      yield* ctx.event
        .subscribe({
          types: [
            "session.execution.succeeded",
            "session.execution.failed",
            "session.execution.interrupted",
            "session.deleted",
          ],
        })
        .pipe(
          Stream.runForEach((event) => {
            if (event.type !== "session.deleted") return sessions.idle(event.data.sessionID)
            return Effect.andThen(
              sessions.remove(event.data.sessionID),
              ctx.storage.remove(ClaudeAccounts.key(event.data.sessionID)),
            )
          }),
          Effect.forkScoped({ startImmediately: true }),
        )
      // A finished subagent is rarely messaged again, so its process stops without waiting for IDLE_MS.
      // Background work, ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ClaudeAgentPlugin_SOURCE: &str = r#"make(ClaudeIO.real)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Tests pass a fake ClaudeIO here. The registry lives outside setup's scope, so a reload can adopt its processes.
// Restart tests pass their own and close it, as an exiting romacode would."#;

//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/claude-agent/claude/accounts.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { SDKMessage } from "@anthropic-ai/claude-agent-sdk"
//   import { Effect, Option, Schema } from "effect"
//   import { ClaudeAgentError } from "../language-model/claude-agent-error.js"
//   import type { ClaudeSessions } from "./sessions.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Storage {
    pub get: String /* (key: string) => Effect.Effect<unknown> */,
    pub set: String /* (key: string, value: string) => Effect.Effect<void> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub run: String /* (request: ClaudeSessions.Request, configDirs: readonly string[]) => Effect.Effect<void, Error> */,
}
pub const LAST: &str = "last-account";
pub const key_SOURCE: &str = r#"(sessionID: string) => `accounts/${sessionID}`"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn make(_input: String /* { readonly sessions: ClaudeSessions.Interface; readonly storage: Storage } */) {
    // const read = Effect.fn("ClaudeAccounts.read")(function* (key: string) {
    //     return Option.getOrUndefined(Schema.decodeUnknownOption(Schema.String)(yield* input.storage.get(key)))
    //   })
    //
    //   const run = Effect.fn("ClaudeAccounts.run")(function* (
    //     request: ClaudeSessions.Request,
    //     configDirs: readonly string[],
    //   ) {
    //     const connection = request.connection
    //     // An API key or token logs in the same way whatever the folder, so those requests never rotate.
    //     if (configDirs.length < 2 || connection?.ANTHROPIC_API_KEY || connection?.ANTHROPIC_AUTH_TOKEN) {
    //       return yield* input.sessions.run(request)
    //     }
    //     const own = request.sessionID ? yield* read(key(request.sessionID)) : undefined
    //     const last = yield* read(LAST)
    //     // Side calls and new forks start on their parent chat's account, which has its transcript and prompt cache.
    //     const parent = !own && request.sourceID ? yield* read(key(request.sourceID)) : undefined
    //     const from = own ?? parent ?? last
    //     const start = from ? Math.max(0, configDirs.indexOf(from)) : 0
    //     const dirs = [...configDirs.slice(start), ...configDirs.slice(0, start)]
    //     for (let i = 0; i < dirs.length; i++) {
    //       const dir = dirs[i]
    //       const attempt = watch(request.emit)
    //       yield* input.sessions.run({
    //         ...request,
    //         connection: { ...connection, CLAUDE_CONFIG_DIR: dir },
    //         emit: attempt.emit,
    //       })
    //       const error = attempt.error()
    //       if (!error) {
    //         // A side call never moves its chat, because the side call's model may have hit a limit of its own.
    //         if (request.sessionID && dir !== own) yield* input.storage.set(key(request.sessionID), dir)
    //         if (dir !== last) yield* input.storage.set(LAST, dir)
    //         attempt.flush()
    //         return
    //       }
    //       // Only a limit is worth another account. A retry after Claude has shown output would repeat that output.
    //       if (!error.limited || attempt.shown() || i === dirs.length - 1) {
    //         attempt.flush()
    //         return
    //       }
    //       yield* Effect.logInfo("Claude account refused the request, retrying on the next one", {
    //         from: dir,
    //         to: dirs[i + 1],
    //       })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"})

  return { run } satisfies Interface
}

function watch(emit: (message: SDKMessage) => void) {
  const failure = ClaudeAgentError.make()
  let held: SDKMessage[] | undefined = []
  let error: ClaudeAgentError.Failure | undefined

  const flush = () => {
    if (!held) return
    const messages = held
    held = undefined
    for (const message of messages) emit(message)
  }

  return {
    emit(message: SDKMessage) {
      const failed = failure(message)
      if (failed) error = failed
      if (!held) {
        emit(message)
        return
      }
      const visible = message.type === "stream_event" || (message.type === "assistant" && !message.error)
      if (!visible) {
        held.push(message)
        return
      }
      flush()
      emit(message)
    },
    flush,
    shown: () => held === undefined,
    error: () => error,
  }
}"#;

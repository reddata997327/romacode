//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/acp/client.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ClientError } from "@romacode/client/effect"
//   import {
//   import { Session } from "@romacode/schema/session"
//   import { Effect, Schema } from "effect"
//   import { HttpClientError } from "effect/http"
//   import { ACPError } from "./error"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns Effect.Effect<never, ACPError.Error>).
pub fn classify(_error: String) {
    // if (
    //     error instanceof ClientError &&
    //     HttpClientError.isHttpClientError(error.cause) &&
    //     // The client reports a failed body read as a `DecodeError` with a cause
}
pub fn decodeSessionID(_value: String) {
    // return Schema.decodeUnknownEffect(Session.ID)(value).pipe(
    //     Effect.mapError(() => new ACPError.InvalidRequestError({ message: "Invalid session ID", field: "sessionID" })),
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"its other `DecodeError`s have none.
    (error.cause.reason._tag === "TransportError" ||
      (error.cause.reason._tag === "DecodeError" && error.cause.reason.cause !== undefined))
  )
    return Effect.fail(new ACPError.ServerUnavailableError())
  if (error instanceof SessionNotFoundError)
    return Effect.fail(new ACPError.SessionNotFoundError({ sessionId: error.sessionID }))
  if (error instanceof InvalidRequestError)
    return Effect.fail(new ACPError.InvalidRequestError({ message: error.message, field: error.field }))
  if (error instanceof InvalidCursorError)
    return Effect.fail(new ACPError.InvalidRequestError({ message: error.message, field: "cursor" }))
  if (error instanceof CommandNotFoundError)
    return Effect.fail(new ACPError.InvalidRequestError({ message: error.message, field: "prompt" }))
  // The message is the command's own, such as its usage, so the client shows it instead of a generic failure.
  if (error instanceof CommandExecutionError)
    return Effect.fail(
      new ACPError.ServiceFailureError({
        safeMessage: error.message,
        service: "command",
        errorName: "CommandExecutionError",
      }),
    )
  return Effect.die(error)
}"#;

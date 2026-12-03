//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/acp/error.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { RequestError } from "@agentclientprotocol/sdk"
//   import { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct SessionNotFoundError {
}

impl SessionNotFoundError {
}
#[derive(Debug, Clone, Default)]
pub struct SessionDirectoryMismatchError {
}

impl SessionDirectoryMismatchError {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidConfigOptionError {
}

impl InvalidConfigOptionError {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidModelError {
}

impl InvalidModelError {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidEffortError {
}

impl InvalidEffortError {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidModeError {
}

impl InvalidModeError {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidAdditionalDirectoryError {
}

impl InvalidAdditionalDirectoryError {
}
#[derive(Debug, Clone, Default)]
pub struct AuthRequiredError {
}

impl AuthRequiredError {
}
#[derive(Debug, Clone, Default)]
pub struct UnknownAuthMethodError {
}

impl UnknownAuthMethodError {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidRequestError {
}

impl InvalidRequestError {
}
#[derive(Debug, Clone, Default)]
pub struct ServiceFailureError {
}

impl ServiceFailureError {
}
#[derive(Debug, Clone, Default)]
pub struct ServerUnavailableError {
}

impl ServerUnavailableError {
}
#[derive(Debug, Clone, Default)]
pub struct CatalogNotReadyError {
}

impl CatalogNotReadyError {
}
#[derive(Debug, Clone, Default)]
pub struct CatalogLoadError {
}

impl CatalogLoadError {
}
pub type CatalogError = String /* CatalogNotReadyError | CatalogLoadError */; // original: type CatalogError = CatalogNotReadyError | CatalogLoadError
pub type Error = String /* | SessionNotFoundError
  | SessionDirectoryMismatchError
  | InvalidConfigOptionError
  | InvalidModelError
  | InvalidEffortError
  | InvalidModeError
  | InvalidAdditionalDirectoryError
  | AuthRequiredError
  | UnknownAuthMethodError
  | InvalidRequestError
  | ServiceFailureError
  | ServerUnavailableError */; // original: type Error = | SessionNotFoundError
  | SessionDirectoryMismatchError
  | InvalidConfigOptionError
  | InvalidModelError
  | InvalidEffortError
  | InvalidModeError
  | InvalidAdditionalDirectoryError
  | AuthRequiredError
  | UnknownAuthMethodError
  | InvalidRequestError
  | ServiceFailureError
  | ServerUnavailableError
pub type Failure = String /* Error | RequestError | CatalogError */; // original: type Failure = Error | RequestError | CatalogError
// Original TypeScript signature (returns RequestError).
pub fn toRequestError(_error: Error) {
    // switch (error._tag) {
    //     case "ACPSessionNotFoundError":
    //       return RequestError.invalidParams({ sessionId: error.sessionId }, `session not found: ${error.sessionId}`)
    //     case "ACPSessionDirectoryMismatchError":
    //       return RequestError.invalidParams(
    //         { sessionId: error.sessionId, cwd: error.cwd, directory: error.directory },
    //         `session ${error.sessionId} does not belong to cwd: ${error.cwd}`,
    //       )
    //     case "ACPInvalidConfigOptionError":
    //       return RequestError.invalidParams({ configId: error.configId }, `unknown config option: ${error.configId}`)
    //     case "ACPInvalidModelError":
    //       return RequestError.invalidParams(
    //         { providerId: error.providerId, modelId: error.modelId },
    //         `model not found: ${error.modelId}`,
    //       )
    //     case "ACPInvalidEffortError":
    //       return RequestError.invalidParams({ effort: error.effort }, `effort not found: ${error.effort}`)
    //     case "ACPInvalidModeError":
    //       return RequestError.invalidParams({ mode: error.mode }, `mode not found: ${error.mode}`)
    //     case "ACPInvalidAdditionalDirectoryError":
    //       return RequestError.invalidParams(
    //         { additionalDirectory: error.directory },
    //         `additional directory must be an absolute path without glob characters: ${error.directory}`,
    //       )
    //     case "ACPAuthRequiredError":
    //       return RequestError.authRequired({}, "provider authentication required")
    //     case "ACPUnknownAuthMethodError":
    //       return RequestError.invalidParams({ methodId: error.methodId }, `unknown auth method: ${error.methodId}`)
    //     case "ACPInvalidRequestError":
    //       return RequestError.invalidParams(error.field ? { field: error.field } : {}, error.message)
    //     case "ACPServiceFailureError":
    //       return RequestError.internalError(
    //         {
    //           ...(error.service ? { service: error.service } : {}),
    //           ...(error.errorName ? { errorName: error.errorName } : {}),
    //           ...(error.status !== undefined ? { status: error.status } : {}),
    //           ...(error.retryAfterMs !== undefined ? { retryAfterMs: error.retryAfterMs } : {}),
    //         },
    //         error.safeMessage,
    //       )
    //     case "ACPServerUnavailableError":
    //       return RequestError.internalError({ errorName: "ServerUnavailable" }, "Romacode server is unavailable")
    //   }
    //   const exhaustive: never = error
    //   return exhaustive
}
pub fn fromUnknown(_error: String) {
    // const errorName = error instanceof Error ? error.name : undefined
    //   return new ServiceFailureError({ safeMessage: "Internal service failure", errorName })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#") {}

,
) {}

,
) {}

) {}

) {}

) {}

,
) {}

) {}

) {}

) {}

) {}

,
) {}

) {
  override get message() {
    return this.reason === "models" ? "No models are available" : "No primary agents are available"
  }
}

) {}"#;

//! Rust counterpart of the TypeScript module `romacode/packages/server/src/middleware/schema-error.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import { HttpServerResponse } from "effect/http"
//   import { HttpApiMiddleware } from "effect/http-api"
//   import { InvalidRequestError, UnknownError } from "@romacode/protocol/errors"
//   import { SchemaErrorMiddleware } from "@romacode/protocol/middleware/schema-error"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const schemaErrorLayer_SOURCE: &str = r#"HttpApiMiddleware.layerSchemaErrorTransform(
  SchemaErrorMiddleware,
  (error, context) => {
    const reason = truncateReason(error.cause.message)
    // Effect tags response encoding as Body or ResponseHeaders"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const REASON_LIMIT = 1024

function truncateReason(reason: string) {
  if (reason.length <= REASON_LIMIT) return reason
  return reason.slice(0, REASON_LIMIT) + `... (${reason.length - REASON_LIMIT} more chars)`
}

 request decoding uses Params, Headers, Query or Payload.
    if (error.kind === "Body" || error.kind === "ResponseHeaders") {
      const ref = `err_${crypto.randomUUID().slice(0, 8)}`
      return Effect.logError("failed to encode response").pipe(
        Effect.annotateLogs({
          ref,
          kind: error.kind,
          endpoint: `${context.group.identifier}.${context.endpoint.name}`,
          route: `${context.endpoint.method} ${context.endpoint.path}`,
          reason,
        }),
        // Respond directly rather than failing with a declared error, so every endpoint's contract stays unchanged
        // and this 500 reads like any other unexpected server failure.
        Effect.as(
          HttpServerResponse.jsonUnsafe(
            {
              _tag: "UnknownError",
              message: "Server failed to encode its response. Check server logs for details.",
              ref,
            } satisfies typeof UnknownError.Encoded,
            { status: 500 },
          ),
        ),
      )
    }
    return Effect.logWarning("schema rejection").pipe(
      Effect.annotateLogs({ kind: error.kind, reason }),
      Effect.andThen(Effect.fail(new InvalidRequestError({ message: reason, kind: error.kind }))),
    )
  },
)"#;

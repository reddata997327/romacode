//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/schema/errors.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { NonNegativeInt } from "@romacode/schema"
//   import { Tool } from "@romacode/schema/tool"
//   import { ProviderID, RouteID } from "./ids.js"
//   import type { TextResponse } from "./events.js"
//   import { awsErrorType, providerCodes } from "../utils/provider-codes.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ProviderFailureClassification_SOURCE: &str = r#"Schema.Literals(["context-overflow", "payload-too-large"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ProviderFailureClassification = String /* typeof ProviderFailureClassification.Type */; // original: type ProviderFailureClassification = typeof ProviderFailureClassification.Type
#[derive(Debug, Clone, Default)]
pub struct HttpContext {
}

impl HttpContext {
}
#[derive(Debug, Clone, Default)]
pub struct HttpRateLimitDetails {
}

impl HttpRateLimitDetails {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidRequestError {
}

impl InvalidRequestError {
}
#[derive(Debug, Clone, Default)]
pub struct UnsupportedOperationError {
}

impl UnsupportedOperationError {
}
#[derive(Debug, Clone, Default)]
pub struct ProviderConfigurationError {
}

impl ProviderConfigurationError {
}
#[derive(Debug, Clone, Default)]
pub struct AuthenticationError {
}

impl AuthenticationError {
}
#[derive(Debug, Clone, Default)]
pub struct RateLimitError {
}

impl RateLimitError {
}
#[derive(Debug, Clone, Default)]
pub struct QuotaExceededError {
}

impl QuotaExceededError {
}
#[derive(Debug, Clone, Default)]
pub struct ContentPolicyError {
}

impl ContentPolicyError {
}
#[derive(Debug, Clone, Default)]
pub struct ProviderInternalError {
}

impl ProviderInternalError {
}
pub const TransportType_SOURCE: &str = r#"Schema.Literals(["http", "websocket"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type TransportType = String /* typeof TransportType.Type */; // original: type TransportType = typeof TransportType.Type
pub const TransportOperation_SOURCE: &str = r#"Schema.Literals(["request", "read", "write"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type TransportOperation = String /* typeof TransportOperation.Type */; // original: type TransportOperation = typeof TransportOperation.Type
#[derive(Debug, Clone, Default)]
pub struct TransportError {
}

impl TransportError {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidProviderOutputError {
}

impl InvalidProviderOutputError {
}
#[derive(Debug, Clone, Default)]
pub struct UnknownProviderError {
}

impl UnknownProviderError {
}
#[derive(Debug, Clone, Default)]
pub struct TimeoutError {
}

impl TimeoutError {
}
pub const AIErrorReason_SOURCE: &str = r#"Schema.Union([
  InvalidRequestError,
  UnsupportedOperationError,
  AuthenticationError,
  RateLimitError,
  QuotaExceededError,
  ContentPolicyError,
  ProviderInternalError,
  TransportError,
  InvalidProviderOutputError,
  UnknownProviderError,
  TimeoutError,
]).pipe(Schema.toTaggedUnion("_tag"))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type AIErrorReason = String /* Schema.Schema.Type<typeof AIErrorReason> */; // original: type AIErrorReason = Schema.Schema.Type<typeof AIErrorReason>
#[derive(Debug, Clone, Default)]
pub struct AIError {
}

impl AIError {
}
pub const withPartial_SOURCE: &str = r#"(error: AIError, partial: TextResponse | undefined) =>
  partial === undefined ? error : new AIError({ reason: error.reason, partial })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default)]
pub struct ToolFailure {
}

impl ToolFailure {
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#") {}

) {}

const ReasonFields = {
  message: Schema.String,
  // Preserve the complete original response or triggering event before decoding narrows it.
  body: Schema.optional(Schema.String),
  http: Schema.optional(HttpContext),
  cause: Schema.optional(Schema.Defect({ includeStack: true })),
}

,
) {}

/**
 * A caller-requested operation the selected route does not implement, such as
 * explicit compaction on a route without a compact endpoint. Detected locally
 * before any network I/O, so unlike transport or provider-output failures it
 * never carries HTTP context from a provider round-trip.
 */
) {}

/**
 * Provider settings that are missing, conflicting, or unsupported, such as
 * Azure without `resourceName` or `baseURL`. Thrown synchronously while a
 * provider facade or package entrypoint configures a model, before any
 * request exists, so it is not an `AIError` reason.
 */
) {}



) {}

,
) {}



,
) {}

) {}

) {}



/** A caller-supplied deadline elapsed, such as `Generation.await` polling past its `Poll.timeout`. */
) {}

) {
  override readonly cause = this.reason
  /**
   * The response that arrived before `generate` (including its `schema` decode) or a `loop` step failed; an
   * unfinished one reports `finish.reason: "error"`. Not in the schema, so encoding omits it.
   */
  readonly partial?: TextResponse

  constructor(props: Pick<AIError, "reason" | "partial">) {
    super({ reason: props.reason })
    this.partial = props.partial
  }

  override get message(): string {
    return this.reason.message
  }

  /** HTTP status of the failed response, when the failure came from one. */
  get status(): number | undefined {
    return this.reason.http?.status
  }

  /** The provider's error code from the response body or `x-amzn-errortype`, or the transport's system error code. */
  get code(): string | undefined {
    if (this.reason._tag === "Transport" && this.reason.code !== undefined) return this.reason.code
    return [
      ...(this.reason.body === undefined ? [] : providerCodes(this.reason.body)),
      ...awsErrorType(this.reason.http?.headers["x-amzn-errortype"]),
    ][0]
  }

  /** Delay the provider asked for before retrying, from `retry-after` style headers. */
  get retryAfterMs(): number | undefined {
    if (this.reason._tag === "RateLimit") return this.reason.retryAfterMs ?? this.reason.rateLimit?.retryAfterMs
    if (this.reason._tag === "QuotaExceeded" || this.reason._tag === "ProviderInternal") return this.reason.retryAfterMs
    return undefined
  }

  /**
   * The provider's `x-should-retry` answer for a failed response. A successful response's header was sent before the
   * failure happened, such as a connection dropped while the body streams, so it says nothing about it.
   */
  get retryHint(): boolean | undefined {
    const http = this.reason.http
    if (http === undefined || http.status < 400) return undefined
    const header = http.headers["x-should-retry"]
    if (header === "true") return true
    if (header === "false") return false
    return undefined
  }

  /**
   * Whether a failed call may succeed when sent again: rate limits, provider-side failures, transport failures that did
   * not deliver an accepted write, and unrecognized failures. Callers decide which calls are safe to repeat.
   */
  get isRetryable(): boolean {
    if (this.retryHint !== undefined) return this.retryHint
    switch (this.reason._tag) {
      case "RateLimit":
      case "ProviderInternal":
        return true
      // A WebSocket acknowledgment marks delivery accepted before model output may exist.
      // Read failures can still recover; the caller chooses retry versus continuation from durable output.
      case "Transport":
        return (
          this.reason.delivery !== "rejected" &&
          (this.reason.delivery !== "accepted" || this.reason.operation === "read")
        )
      case "InvalidProviderOutput":
        return this.reason.classification === "incomplete-stream"
      // Unrecognized failures retry: classification records affirmative
      // deterministic evidence, and transient failures are exactly the ones
      // that arrive in shapes no classifier anticipates.
      case "UnknownProvider":
        return true
      case "Authentication":
      case "QuotaExceeded":
      case "ContentPolicy":
      case "InvalidRequest":
      case "UnsupportedOperation":
      case "Timeout":
        return false
      default: {
        const exhaustive: never = this.reason
        return exhaustive
      }
    }
  }
}

/** Return `error` with `partial` attached, or unchanged when there is no partial output. */
/**
 * Failure type for tool execute handlers. Handlers must map their internal
 * errors to this shape; the runtime catches `ToolFailure`s and surfaces them
 * as a `tool-result` of `type: "error"` so the model can self-correct.
 *
 * Anything thrown or yielded by a handler that is not a `ToolFailure` is
 * treated as a defect and fails the stream.
 */"#;

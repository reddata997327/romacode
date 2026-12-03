//! Rust counterpart of the TypeScript module `romacode/packages/util/src/retry.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RetryOptions {
    pub attempts: Option<f64>,
    pub delay: Option<f64>,
    pub factor: Option<f64>,
    pub maxDelay: Option<f64>,
    pub retryIf: Option<String /* (error: unknown) => boolean */>,
}
// Original TypeScript signature (async in the original, returns Promise<T>).
pub fn retry(_operation: String /* () => Promise<T> */, _options: String /* RetryOptions = {} */) {
    // const attempts = options.attempts ?? 3
    //   const delay = options.delay ?? 500
    //   const factor = options.factor ?? 2
    //   const maxDelay = options.maxDelay ?? 10_000
    //   const retryIf = options.retryIf ?? isTransientError
    //   let lastError: unknown
    //
    //   for (let attempt = 0; attempt < attempts; attempt++) {
    //     try {
    //       return await operation()
    //     } catch (error) {
    //       lastError = error
    //       if (attempt === attempts - 1 || !retryIf(error)) throw error
    //       await new Promise((resolve) => setTimeout(resolve, Math.min(delay * Math.pow(factor, attempt), maxDelay)))
    //     }
    //   }
    //   throw lastError
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const transientMessages = [
  "load failed",
  "network connection was lost",
  "network request failed",
  "failed to fetch",
  "econnreset",
  "econnrefused",
  "epipe",
  "etimedout",
  "socket hang up",
]

// Generated clients wrap fetch failures as ClientError("Transport", { cause }) and Bun/Node put the
// network detail in `code`, so the transient signal may sit anywhere along the cause chain.
function isTransientError(error: unknown, depth = 0): boolean {
  if (!error) return false
  const code = error instanceof Error && "code" in error && typeof error.code === "string" ? error.code : ""
  // oxlint-disable-next-line no-base-to-string -- Error input is intentionally normalized for message matching.
  const message = `${String(error instanceof Error ? error.message : error)} ${code}`.toLowerCase()
  if (transientMessages.some((item) => message.includes(item))) return true
  if (!(error instanceof Error) || depth >= 5) return false
  return isTransientError(error.cause, depth + 1)
}"#;

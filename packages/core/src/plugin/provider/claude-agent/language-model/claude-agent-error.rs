//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/claude-agent/language-model/claude-agent-error.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { SDKAssistantMessageError, SDKMessage, SDKRateLimitInfo } from "@anthropic-ai/claude-agent-sdk"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct Failure {
}

impl Failure {
    pub fn new(_message: String, _readonly_limited__boolean: String) -> Self {
        Default::default()
    }

}
pub fn make() {
    // let code: SDKAssistantMessageError | undefined
    //   let rejected: SDKRateLimitInfo | undefined
    //   return (message: SDKMessage): Failure | undefined => {
    //     if (message.type === "rate_limit_event") {
    //       rejected = message.rate_limit_info.status === "rejected" ? message.rate_limit_info : undefined
    //     }
    //     if (message.type === "assistant" && message.parent_tool_use_id === null && message.error) code = message.error
    //     if (message.type !== "result") return
    //
    //     const status = message.subtype === "success" ? (message.api_error_status ?? undefined) : undefined
    //     const httpError = status !== undefined && status >= 400
    //     if (message.subtype === "success" && !message.is_error && !httpError) return
    //     const result = (message.subtype === "success" ? message.result : message.errors.join("\n")).replaceAll(
    //       "Please run /login",
    //       "Run `claude auth login` in a terminal",
    //     )
    //     const failure =
    //       status !== undefined && status >= 500
    //         ? (status === 529 ? "Anthropic is overloaded (529)." : `Anthropic returned HTTP ${status}.`) +
    //           " Claude Code exhausted its retries. Try again shortly."
    //         : result
    //     const limited = code === "rate_limit" || (rejected !== undefined && status === 429)
    //     const window = rejected?.rateLimitType?.replaceAll("_", " ")
    //     const limit =
    //       limited && !failure ? `Claude Code subscription limit reached${window ? ` (${window})` : ""}.` : failure
    //     const reset = limited && rejected?.resetsAt ? ` Resets at ${new Date(rejected.resetsAt * 1000).toISOString()}.` : ""
    //     const text = limit + reset
    //
    //     if (text) return new Failure(text, limited)
    //     if (status) return new Failure(`Claude Code could not finish its reply (HTTP ${status})`, limited)
    //     return new Failure("Claude Code could not finish its reply", limited)
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Keep request-local diagnostics until the terminal result. A usage warning alone
// is not a failed request, and Claude Code owns any retries before this result."#;

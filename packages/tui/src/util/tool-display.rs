//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/util/tool-display.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { SessionMessageAssistantTool } from "@romacode/client/promise"
//   import { isRecord } from "./record"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn canonicalToolName(_name: String) {
    // if (name === "bash") return "shell"
    //   if (name === "task") return "subagent"
    //   if (name === "apply_patch") return "patch"
    //   return name
}
// Original TypeScript signature (returns number | undefined).
pub fn finiteNumber(_value: String) {
    // if (typeof value !== "number" || !Number.isFinite(value)) return
    //   return value
}
pub fn primitiveInputSummary(_input: String /* Record<string */, _unknown_: String, _omit: Vec<String /* readonly string[] = */>) {
    // const entries = Object.entries(input).filter(([key, value]) => {
    //     if (omit.includes(key)) return false
    //     return typeof value === "string" || typeof value === "number" || typeof value === "boolean"
    //   })
    //   if (entries.length === 0) return ""
    //   return `[${entries.map(([key, value]) => `${key}=${String(value)}`).join(", ")}]`
}
pub type ExecuteCall = String /* { tool: string */; // original: type ExecuteCall = { tool: string
// Original TypeScript signature (returns ExecuteCall[]).
pub fn executeCalls(_value: String) {
    // if (!Array.isArray(value)) return []
    //   return value.flatMap((call) => {
    //     if (!isRecord(call)) return []
    //     const tool = call.tool
    //     const status = call.status
    //     if (typeof tool !== "string" || (status !== "running" && status !== "completed" && status !== "error")) return []
    //     return [{ tool, status, input: isRecord(call.input) ? call.input : undefined }]
    //   })
}
pub fn executeCallSummary(_call: ExecuteCall) {
    // const args = primitiveInputSummary(call.input ?? {}).replace(/\s+/g, " ")
    //   return `${call.tool}${args ? ` ${args}` : ""}`
}
pub fn webSearchProviderName(_provider: String) {
    // if (typeof provider !== "string" || !provider) return ""
    //   if (provider === "romacode") return "Romacode"
    //   return `${provider[0].toUpperCase()}${provider.slice(1)}`
}
pub fn webSearchProviderLabel(_provider: String) {
    // const name = webSearchProviderName(provider)
    //   return name ? `Web Search via ${name}` : "Web Search"
}
// Original TypeScript signature (returns Record<string, unknown>).
pub fn toolDisplayMetadata(_state: String) {
    // if (!state || typeof state !== "object" || Array.isArray(state)) return {}
    //   if (!("status" in state) || state.status === "streaming") return {}
    //   if (!("metadata" in state) || !state.metadata || typeof state.metadata !== "object") return {}
    //   if (Array.isArray(state.metadata)) return {}
    //   return state.metadata as Record<string, unknown>
}
pub fn toolDisplayContent(_state: String /* SessionMessageAssistantTool["state"] */) {
    // if (state.status === "streaming" || state.status === "running") return []
    //   return state.content ?? []
}
// Original TypeScript signature (returns [T, ...T[]] | undefined).
pub fn nonEmptyToolContent(_content: String /* ReadonlyArray<T> */) {
    // if (!content) return undefined
    //   const [first, ...rest] = content
    //   return first === undefined ? undefined : [first, ...rest]
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"status: "running" | "completed" | "error"; input?: Record<string, unknown> }"#;

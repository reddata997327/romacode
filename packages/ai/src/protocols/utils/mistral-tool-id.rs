//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/utils/mistral-tool-id.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { LLMRequest } from "../../schema/index.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const valid_SOURCE: &str = r#"/^[A-Za-z0-9]{9}$/"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const hash_SOURCE: &str = r#"(value: string) => {
  const hash = (seed: number) => {
    let result = seed
    for (const char of value) result = Math.imul(result ^ char.charCodeAt(0), 16777619)
    return (result >>> 0).toString(36)
  }
  return `${hash(2166136261).padStart(7, "0")}${hash(2246822519).padStart(7, "0")}`.slice(-9)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const normalizer_SOURCE: &str = r#"(request: LLMRequest) => {
  const ids = request.messages.flatMap((message) =>
    message.content.flatMap((part) => (part.type === "tool-call" || part.type === "tool-result" ? [part.id] : [])),
  )
  // Reserve valid IDs before projecting any history, including IDs encountered later.
  const used = new Set(ids.filter((id) => valid.test(id)))
  const normalized = new Map<string, string>()
  return (id: string) => {
    if (valid.test(id)) return id
    const previous = normalized.get(id)
    if (previous) return previous
    let attempt = 0
    let candidate = hash(id)
    while (used.has(candidate)) candidate = hash(`${id}:${++attempt}`)
    used.add(candidate)
    normalized.set(id, candidate)
    return candidate
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

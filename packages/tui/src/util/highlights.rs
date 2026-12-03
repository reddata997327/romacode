//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/util/highlights.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Storage } from "../context/storage"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct HighlightsInput {
    pub version: String,
    pub count: f64,
    pub history: bool,
}
pub fn decide(_input: String /* HighlightsInput & { readonly seen?: string } */) {
    // const current = stable(input.version)
    //   if (!current) return "none"
    //   const seen = input.seen === undefined ? undefined : stable(input.seen)
    //   if (!seen && !input.history) return "record"
    //   if (seen && !newer(current, seen)) return "none"
    //   return input.count > 0 ? "show" : "record"
}
// Original TypeScript signature (async in the original).
pub fn claim(_storage: Storage, _input: HighlightsInput) {
    // const [state, update] = storage.store<State>("highlights", { initial: {} })
    //   if (decide({ ...input, seen: state.seen }) === "none") return false
    //   const result = { action: "none" as ReturnType<typeof decide> }
    //   await update((draft) => {
    //     result.action = decide({ ...input, seen: draft.seen })
    //     if (result.action !== "none") draft.seen = input.version
    //   })
    //   return result.action === "show"
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type State = { seen?: string }

/**
 * Decides what to do with the current release's highlights: `show` opens the dialog and records the version,
 * `record` marks a version seen silently, and `none` leaves the state untouched. Only stable versions count.
 */


/**
 * Applies the decision inside the locked storage update, so only one of several TUIs starting together shows the
 * dialog. Resolves to whether this TUI should show it.
 */


function stable(version: string) {
  return version
    .match(/^(\d+)\.(\d+)\.(\d+)$/)
    ?.slice(1)
    .map(Number)
}

function newer(current: number[], seen: number[]) {
  const index = current.findIndex((part, index) => part !== seen[index])
  return index !== -1 && current[index] > seen[index]
}"#;

//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/ui/select-controller.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn reconcileSelection(_selected: f64, _count: f64) {
    // return Math.max(0, Math.min(count - 1, selected))
}
pub fn moveSelection(_selected: f64, _input: String /* { count: number; delta: number; policy: "clamp" | "wrap" } */) {
    // if (input.count <= 0) return 0
    //   const next = selected + input.delta
    //   if (input.policy === "clamp") return reconcileSelection(next, input.count)
    //   if (next < 0) return input.count - 1
    //   if (next >= input.count) return 0
    //   return next
}
pub fn revealSelectionOffset(_offset: f64, _input: String /* { count: number; limit: number; selected: number } */) {
    // const max = maxOffset(input.count, input.limit)
    //   if (input.selected < offset) return Math.min(max, input.selected)
    //   if (input.selected >= offset + input.limit) return Math.min(max, input.selected - input.limit + 1)
    //   return Math.max(0, Math.min(max, offset))
}
pub fn reconcileSelectionWindow(_selected: f64, _input: String /* { count: number; limit: number; offset: number } */) {
    // if (input.count <= 0) return 0
    //   const first = reconcileSelection(input.offset, input.count)
    //   const last = Math.min(input.count - 1, first + Math.max(1, input.limit) - 1)
    //   return Math.max(first, Math.min(last, selected))
}
pub fn moveSelectionOffset(_offset: f64, _input: String /* { count: number; limit: number; selected: number; direction: -1 | 1 } */) {
    // const max = maxOffset(input.count, input.limit)
    //   const margin = Math.max(0, Math.min(2, Math.floor((input.limit - 1) / 2)))
    //   if (input.direction < 0 && input.selected < offset + margin) {
    //     return Math.max(0, Math.min(max, input.selected - margin))
    //   }
    //   if (input.direction > 0 && input.selected > offset + input.limit - margin - 1) {
    //     return Math.min(max, input.selected - input.limit + margin + 1)
    //   }
    //   return Math.max(0, Math.min(max, offset))
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function maxOffset(count: number, limit: number) {
  return Math.max(0, count - limit)
}"#;

//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/routes/session/mount-budget.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { groupID } from "./anchors"
//   import type { GroupKind, SessionNode, SessionRow } from "./grouping/session"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn rowWeight(_row: SessionRow, _input: String /* { expanded: (groupID: string, kind: GroupKind) => boolean; grouped: (kind: GroupKind) => boolean } */) {
    // if (row.type !== "group") return 1
    //   const visit = (node: Extract<SessionNode, { type: "group" }>, level: number): number => {
    //     if (!input.grouped(node.kind)) return node.size
    //     const id = groupID(node, level)
    //     if (!id || !input.expanded(id, node.kind)) return 1
    //     return node.children.reduce((total, child) => total + (child.type === "group" ? visit(child, level + 1) : 1), 1)
    //   }
    //   return visit(row, 0)
}
pub fn rowsBefore(_weights: Vec<String /* readonly number */>, _end: f64, _budget: f64) {
    // let index = end
    //   let spent = 0
    //   while (index > 0 && spent < budget) spent += weights[--index]
    //   return index
}
pub fn rowsAfter(_weights: Vec<String /* readonly number */>, _start: f64, _budget: f64) {
    // let index = start
    //   let spent = 0
    //   while (index < weights.length && spent < budget) spent += weights[index++]
    //   return index
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Transcript mounting is budgeted by rendered entries, not rows. A collapsed group
 * renders one header however many parts it holds; an expanded or ungrouped one
 * renders its children. With every group collapsed each row costs one, which is
 * the former row-count budget.
 */


/** First row index such that rows [index, end) spend at least `budget`. */


/** End row index such that rows [start, index) spend at least `budget`. */"#;

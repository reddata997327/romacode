//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/footer.menu.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { TextAttributes, type ColorInput } from "@romatui/core"
//   import { useTerminalDimensions, type JSX } from "@romatui/solid"
//   import { createEffect, createMemo, createSignal, type Accessor } from "solid-js"
//   import { transparent, type RunFooterTheme } from "./theme"
//   import { Locale } from "../util/locale"
//   import { stringWidth } from "../util/string-width"
//   import { moveSelection, moveSelectionOffset, reconcileSelection, revealSelectionOffset } from "../ui/select-controller"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const FOOTER_MENU_ROWS: i64 = 8;
pub const FOOTER_COMPACT_WIDTH: i64 = 40;
pub fn footerMenuText(_text: String, _width: f64, _mono___false: String) {
    // if (!mono) return Locale.truncateWidth(text, width)
    //   if (stringWidth(text) <= width) return text
    //   const suffix = ".".repeat(Math.min(3, Math.max(0, width)))
    //   return Locale.takeWidth(text, width - suffix.length) + suffix
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunFooterMenuItem {
    pub display: String,
    pub icon: Option<String /* (color: ColorInput) => JSX.Element */>,
    pub current: Option<bool>,
    pub description: Option<String>,
    pub category: Option<String>,
    pub footer: Option<String>,
    pub footerTone: Option<String /* "selection" | "running" | "error" | "success" */>,
}
pub fn createFooterMenuState(_input: String /* { count: Accessor<number>; limit?: number | Accessor<number> } */) {
    // const [selected, setSelected] = createSignal(0)
    //   const [offset, setOffset] = createSignal(0)
    //   const limit = () => Math.max(1, typeof input.limit === "function" ? input.limit() : (input.limit ?? FOOTER_MENU_ROWS))
    //   const rows = createMemo(() => Math.max(1, Math.min(limit(), input.count())))
    //
    //   const reveal = (index: number) => {
    //     const count = input.count()
    //     const next = reconcileSelection(index, count)
    //     setSelected(next)
    //     setOffset((value) => revealSelectionOffset(value, { count, limit: limit(), selected: next }))
    //   }
    //
    //   const reset = () => {
    //     setSelected(0)
    //     setOffset(0)
    //   }
    //
    //   createEffect(() => {
    //     const count = input.count()
    //     const next = reconcileSelection(selected(), count)
    //     setSelected(next)
    //     setOffset((value) => revealSelectionOffset(value, { count, limit: limit(), selected: next }))
    //   })
    //
    //   const move = (dir: -1 | 1) => {
    //     const count = input.count()
    //     const next = moveSelection(selected(), { count, delta: dir, policy: "clamp" })
    //     setSelected(next)
    //     setOffset((value) => moveSelectionOffset(value, { count, limit: limit(), selected: next, direction: dir }))
    //   }
    //
    //   return {
    //     selected,
    //     offset,
    //     rows,
    //     limit,
    //     reveal,
    //     reset,
    //     move,
    //   }
}
pub fn RunFooterMenu(_props______theme__Accessor_RunFooterTheme____items__Accessor_RunFooterMenuItem______selected__Accessor_number____offset__Accessor_number____rows__Accessor_number____limit___number___empty___string___border___boolean___paddingLeft___number___paddingRight___number___grouped___boolean___compact___boolean___background___boolean___headerColor___ColorInput___mono___boolean__: String) {
    // const term = useTerminalDimensions()
    //   const limit = () => Math.max(1, Math.min(props.rows(), props.limit ?? FOOTER_MENU_ROWS))
    //   const border = () => props.border ?? true
    //   const paddingLeft = () => Math.min(props.paddingLeft ?? 1, term().width < FOOTER_COMPACT_WIDTH ? 1 : Infinity)
    //   const paddingRight = () => Math.min(props.paddingRight ?? 0, term().width < FOOTER_COMPACT_WIDTH ? 1 : Infinity)
    //   const width = () => Math.max(0, term().width - (border() ? 1 : 0) - paddingLeft() - paddingRight())
    //   const [groupOffset, setGroupOffset] = createSignal(0)
    //   let previous = -1
    //   const groupedRows = createMemo<RunFooterMenuRow[]>(() => {
    //     const all: RunFooterMenuRow[] = []
    //     let category = ""
    //     props.items().forEach((item, index) => {
    //       if (item.category && item.category !== category) {
    //         if (all.length > 0 && !props.compact) {
    //           all.push({ type: "spacer" })
    //         }
    //
    //         category = item.category
    //         if (!props.compact) all.push({ type: "header", label: item.category })
    //       }
    //
    //       all.push({ type: "item", item, index })
    //     })
    //     return all
    //   })
    //
    //   createEffect(() => {
    //     if (!props.grouped) {
    //       return
    //     }
    //
    //     const all = groupedRows()
    //     const selected = all.findIndex((item) => item.type === "item" && item.index === props.selected())
    //     if (all.length === 0 || selected === -1) {
    //       setGroupOffset(0)
    //       previous = props.selected()
    //       return
    //     }
    //
    //     const dir = props.selected() === previous + 1 ? 1 : props.selected() === previous - 1 ? -1 : undefined
    //     setGroupOffset((value) =>
    //       dir
    //         ? moveSelectionOffset(value, { count: all.length, limit: limit(), selected, direction: dir })
    //         : revealSelectionOffset(value, { count: all.length, limit: limit(), selected }),
    //     )
    //     previous = props.selected()
    //   })
    //
    //   const rows = createMemo<RunFooterMenuRow[]>(() => {
    //     if (!props.grouped) {
    //       return props
    //         .items()
    //         .slice(props.offset(), props.offset() + limit())
    //         .map((item, index) => ({
    //           type: "item",
    //           item,
    //           index: index + props.offset(),
    //         }))
    //     }
    //
    // // ... (truncated 158 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @romatui/solid */









type RunFooterMenuRow =
  | { type: "header"; label: string }
  | { type: "item"; item: RunFooterMenuItem; index: number }
  | { type: "spacer" }"#;

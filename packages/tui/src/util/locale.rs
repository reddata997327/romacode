//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/util/locale.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { stringWidth } from "./string-width"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn titlecase(_str: String) {
    // return str.replace(/\b\w/g, (c) => c.toUpperCase())
}
// Original TypeScript signature (returns string).
pub fn time(_input: f64) {
    // const date = new Date(input)
    //   return date.toLocaleTimeString(undefined, { timeStyle: "short" })
}
// Original TypeScript signature (returns string).
pub fn datetime(_input: f64) {
    // const date = new Date(input)
    //   const localTime = time(input)
    //   const localDate = date.toLocaleDateString()
    //   return `${localTime} · ${localDate}`
}
// Original TypeScript signature (returns string).
pub fn number(_num: f64) {
    // // 999950+ would round to "1000.0K"
    //   if (num >= 999950) {
    //     return (num / 1000000).toFixed(1) + "M"
    //   } else if (num >= 1000) {
    //     return (num / 1000).toFixed(1) + "K"
    //   }
    //   return num.toString()
}
// Original TypeScript signature (returns string).
pub fn truncate(_str: String, _len: f64) {
    // if (str.length <= len) return str
    //   return str.slice(0, len - 1) + "…"
}
pub fn graphemes(_str: String) {
    // return Array.from(graphemeSegmenter.segment(str), (item) => item.segment)
}
pub fn takeWidth(_str: String, _width: f64) {
    // if (width <= 0) return ""
    //   if (stringWidth(str) <= width) return str
    //
    //   const result: string[] = []
    //   let used = 0
    //   for (const segment of graphemes(str)) {
    //     const next = stringWidth(segment)
    //     if (used + next > width) break
    //     result.push(segment)
    //     used += next
    //   }
    //   return result.join("")
}
// Original TypeScript signature (returns string).
pub fn truncateWidth(_str: String, _width: f64) {
    // if (width <= 0) return ""
    //   if (stringWidth(str) <= width) return str
    //   if (width === 1) return "…"
    //   return takeWidth(str, width - 1) + "…"
}
// Original TypeScript signature (returns string).
pub fn truncateLeft(_str: String, _len: f64) {
    // if (str.length <= len) return str
    //   return "…" + str.slice(-(len - 1))
}
// Original TypeScript signature (returns string).
pub fn truncateMiddle(_str: String, _maxLength: String /* number = 35 */) {
    // if (maxLength <= 0) return ""
    //   if (str.length <= maxLength) return str
    //
    //   const ellipsis = "…"
    //   const keepStart = Math.ceil((maxLength - ellipsis.length) / 2)
    //   const keepEnd = Math.floor((maxLength - ellipsis.length) / 2)
    //   if (keepEnd <= 0) return str.slice(0, keepStart) + ellipsis
    //
    //   return str.slice(0, keepStart) + ellipsis + str.slice(-keepEnd)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const graphemeSegmenter = new Intl.Segmenter(undefined, { granularity: "grapheme" })"#;

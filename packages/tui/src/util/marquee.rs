//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/util/marquee.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Locale } from "./locale"
//   import { stringWidth } from "./string-width"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MarqueeTextPart {
    pub value: String,
    pub separator: bool,
}
pub fn marqueeCycleWidth(_value: String) {
    // return stringWidth(value + GAP)
}
pub fn marqueeOverflows(_value: String, _width: f64) {
    // return stringWidth(value) > width
}
pub fn marqueeText(_value: String, _width: f64, _offset: f64) {
    // return marqueeTextParts(value, width, offset)
    //     .map((part) => part.value)
    //     .join("")
}
// Original TypeScript signature (returns MarqueeTextPart[]).
pub fn marqueeTextParts(_value: String, _width: f64, _offset: f64) {
    // if (width <= 0) return []
    //   if (stringWidth(value) <= width || offset <= 0)
    //     return Locale.graphemes(Locale.takeWidth(value, width)).map((value) => ({ value, separator: false }))
    //
    //   const loop = [
    //     ...Locale.graphemes(value).map((value) => ({ value, separator: false })),
    //     ...Locale.graphemes(GAP).map((value) => ({ value, separator: value === "·" })),
    //   ]
    //   const cursor = offset % marqueeCycleWidth(value)
    //   const parts = [...loop, ...loop]
    //   const start = parts.reduce(
    //     (state, part, index) =>
    //       state.width >= cursor ? state : { index: index + 1, width: state.width + stringWidth(part.value) },
    //     { index: 0, width: 0 },
    //   ).index
    //   const visible = parts.slice(start).reduce(
    //     (state, part) => {
    //       if (state.done) return state
    //       const next = stringWidth(part.value)
    //       if (state.width + next > width) return { ...state, done: true }
    //       return { count: state.count + 1, width: state.width + next, done: false }
    //     },
    //     { count: 0, width: 0, done: false },
    //   ).count
    //   return parts.slice(start, start + visible)
}

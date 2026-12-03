//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/direction.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn isRtl(_element: Element) {
    // return getComputedStyle(element).direction === "rtl"
}
pub fn inlineKey(_event: KeyboardEvent) {
    // if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return event.key
    //   // Listeners on window or document read the page's direction.
    //   const element = event.currentTarget instanceof Element ? event.currentTarget : document.documentElement
    //   if (!isRtl(element)) return event.key
    //   return event.key === "ArrowLeft" ? "ArrowRight" : "ArrowLeft"
    // }
    //
    // /**
    //  * How far an
}
pub fn scrollStart(_element: Element) {
    // return Math.abs(element.scrollLeft)
}
pub fn scrollLeftFor(_element: Element, _offset: f64) {
    // return isRtl(element) ? -offset : offset
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** True when the element lays out right to left (the `dir` it inherits, or a CSS `direction`). */


/**
 * The arrow key as it reads on screen: in right-to-left text ArrowLeft moves forward and ArrowRight
 * moves back, so handlers written for left to right can keep comparing against "ArrowRight".
 */
lement is scrolled from its inline start, as a positive number in both directions
 * (right-to-left scrollers report 0 at the start and negative values after it).
 */


/** The scrollLeft that puts `offset` pixels from the inline start at the start edge. */"#;

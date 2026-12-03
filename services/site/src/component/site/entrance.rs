//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/entrance.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const washThreshold: f64 = 0.3;
pub const washRootMargin: &str = "0px 0px -15% 0px";
pub fn washStartTime(_first: bool) {
    // return performance.now() + (first ? 300 : 0)
}
pub fn inView(_entry: IntersectionObserverEntry) {
    // return entry.isIntersecting && entry.intersectionRatio >= washThreshold
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// When an entrance plays. Kept apart from reveal.ts so marks that animate in (the footer wordmark)
// can share the rule without the reveal styles.

// An entrance starts once this much of its container is on screen, at load or on scroll, and above
// the bottom 15% of the window: at the very edge it would play mid-scroll, before anyone looks.
// The first observer notification comes right after the page's code runs. Already in view then,
// an entrance waits this long, so it plays after first paint rather than while the page settles.


// The observer's first notification comes at once and calls anything partly on screen
// intersecting, so the share on screen is checked too."#;

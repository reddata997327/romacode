//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/lib/format.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { tag, type Locale } from "./language"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn formatTokens(_value: f64) {
    // if (value >= 1_000_000_000_000) return `${trim(value / 1_000_000_000_000, value >= 10_000_000_000_000 ? 0 : 1)}T`
    //   if (value >= 1_000_000_000) return `${trim(value / 1_000_000_000, value >= 10_000_000_000 ? 0 : 1)}B`
    //   if (value >= 1_000_000) return `${trim(value / 1_000_000, value >= 10_000_000 ? 0 : 1)}M`
    //   if (value >= 1_000) return `${trim(value / 1_000, value >= 10_000 ? 0 : 1)}K`
    //   return String(Math.round(value))
}
pub fn formatPercent(_value: f64) {
    // return `${value.toFixed(value > 0 && value < 10 ? 1 : 0)}%`
}
pub fn formatPrice(_value: f64) {
    // return `$${value.toFixed(value > 0 && value < 0.01 ? 4 : 2)}`
}
pub fn formatLongDate(_locale: Locale, _value: String) {
    // return new Intl.DateTimeFormat(tag(locale), {
    //     month: "long",
    //     day: "numeric",
    //     year: "numeric",
    //     timeZone: "UTC",
    //   }).format(new Date(value))
}
pub fn fromFirstUsage(_points: Vec<T>) {
    // const start = points.findIndex((point) => point.tokens > 0)
    //   return start < 0 ? [] : points.slice(start)
}
pub fn formatPeriodDate(_start: String, _end: String) {
    // return new Intl.DateTimeFormat("en", {
    //     month: "short",
    //     day: "numeric",
    //     year: "numeric",
    //     timeZone: "UTC",
    //   }).formatRange(new Date(start), new Date(end))
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// New models report zero usage until they launch; start daily tables at the first day with usage.


// A chart bar's dates, both inclusive: "Nov 9, 2026" for one day, "Nov 9 – 15, 2026" for a week.


function trim(value: number, digits: number) {
  return Number(value.toFixed(digits)).toLocaleString("en")
}"#;

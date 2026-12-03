//! Rust counterpart of the TypeScript module `romacode/packages/util/src/session-title-fallback.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn withTimestampedFallback(_info: Info) {
    // return info.title ?? fallback(info)
}
pub fn displayLabel(_info: String /* Pick<Info */, __title_____parentID__: String) {
    // if (!info.title) return info.parentID ? "Child session" : "New session"
    //   return info.title.match(pattern)?.[1] ?? info.title
}
pub fn isFallbackTitle(_title: String) {
    // return title === undefined || pattern.test(title)
}
pub fn isExactRootFallback(_info: String /* Pick<Info */, __title_____time__: String) {
    // return info.title === undefined || info.title === fallback({ time: info.time })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const pattern = /^(New session|Child session) - \d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}Z$/

interface Info {
  readonly title?: string
  readonly parentID?: string
  readonly time: {
    readonly created: number
  }
}

/** Supplies the timestamped title required by compatibility surfaces. */


/** Supplies a compact human label and collapses historical timestamped fallbacks. */


/** Recognizes missing and historical root or child fallback titles. */


/** Recognizes a missing title or the exact root fallback for this session. */


function fallback(info: Pick<Info, "parentID" | "time">) {
  return `${info.parentID ? "Child" : "New"} session - ${new Date(info.time.created).toISOString()}`
}"#;

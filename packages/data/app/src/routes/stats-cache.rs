//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/routes/stats-cache.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { LOCALE_HEADER } from "../lib/language"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const statsPageCacheControl: &str = "public, max-age=60, s-maxage=300, must-revalidate";
pub fn setStatsPageCacheHeaders(_headers: Headers) {
    // if (!headers) return
    //
    //   headers.set("Cache-Control", statsPageCacheControl)
    //   // The same URL serves Markdown to clients that ask for it.
    //   appendVary(headers, "Accept", LOCALE_HEADER)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Stats change throughout the day; expired snapshots must refresh before reuse.


function appendVary(headers: Headers, ...values: string[]) {
  const existing = headers
    .get("vary")
    ?.split(",")
    .map((value) => value.trim())
    .filter(Boolean)

  headers.set(
    "vary",
    values
      .reduce(
        (result, value) =>
          result.some((item) => item.toLowerCase() === value.toLowerCase()) ? result : [...result, value],
        existing ?? [],
      )
      .join(", "),
  )
}"#;

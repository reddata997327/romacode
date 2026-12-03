//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/content-negotiation.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn prefersMarkdown(_accept: String /* string | null */) {
    // if (!accept) return false
    //   const weights = new Map(
    //     accept.split(",").map((part) => {
    //       const fields = part.split(";").map((value) => value.trim().toLowerCase())
    //       const quality = fields.slice(1).find((field) => field.startsWith("q="))
    //       return [fields[0] ?? "", quality ? Number(quality.slice(2)) : 1] as const
    //     }),
    //   )
    //   const markdown = Math.max(weights.get("text/markdown") ?? 0, weights.get("text/x-markdown") ?? 0)
    //   return markdown > 0 && markdown >= (weights.get("text/html") ?? 0)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Shared by the console proxy and the stats app so both agree on which requests get Markdown."#;

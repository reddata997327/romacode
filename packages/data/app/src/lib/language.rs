//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/lib/language.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { route as localeRoute, strip as localeStrip } from "./locale"
//   import type { Locale } from "./locale"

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
pub const basePath: &str = "/data";
pub const baseUrl: &str = "https://github.com/reddata997327/romacode";
pub fn strip(_pathname: String) {
    // return normalizeDataPathname(pathname)
}
pub fn route(_locale: Locale, _pathname: String) {
    // return localeRoute(locale, normalizeDataPathname(pathname))
}
pub fn localizedUrl(_locale: Locale, _pathname: String) {
    // return `${baseUrl}${route(locale, pathname)}`
}
pub fn pageUrl(_pathname: String) {
    // return `${baseUrl}${pathname}`
}
pub fn markdownUrl(_pathname: String) {
    // return `${baseUrl}${formatPathname(pathname, "md")}`
}
pub fn jsonUrl(_pathname: String) {
    // return `${baseUrl}${formatPathname(pathname, "json")}`
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { Locale } from "./locale"



function normalizeDataPathname(pathname: string) {
  const next = localeStrip(pathname)
  const path = next.startsWith("/") ? next : `/${next}`
  const trailing = path.endsWith("/")
  const segments = path.split("/").filter(Boolean)
  const dataIndex = segments.lastIndexOf(basePath.slice(1))
  const rest = dataIndex === -1 ? segments : segments.slice(dataIndex + 1)
  const normalized = `${basePath}${rest.length ? `/${rest.join("/")}` : "/"}`
  if (trailing && !normalized.endsWith("/")) return `${normalized}/`
  return normalized
}













function formatPathname(pathname: string, extension: "md" | "json") {
  const trimmed = pathname.replace(/\/+$/, "")
  if (trimmed === basePath) return `${basePath}/index.${extension}`
  return `${trimmed}.${extension}`
}"#;

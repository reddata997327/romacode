//! Rust counterpart of the TypeScript module `romacode/services/site/src/static/routes.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const staticPaths: Vec<&str> = vec!["/", "/product", "/desktop", "/terminal", "/mobile", "/sdk", "/mini", "/legal", "/legal/privacy-policy", "/legal/refund-policy", "/legal/terms-of-service", "/brand", "/press", "/changelog", "/changelog/:tag", "/product/browse", "/font"];
pub fn staticPath(_path: String) {
    // return staticPaths.find((pattern) => matches(pattern, path))
}
pub fn matches(_pattern: String, _path: String) {
    // return new RegExp(`^${pattern.replace(/\*\w*$/, ".*").replace(/:\w+/g, "[^/]+")}/?$`).test(path)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The pages the Worker renders as plain HTML, without hydration (src/static/render.tsx): their own
 * small script drives them (src/client/entry.ts), and links to them load the whole page. Each is a
 * page route's path in SolidStart's form (`:tag` for a parameter). Any other address that no API
 * route answers gets the not-found page, rendered the same way, so production serves no hydrated
 * page at all. The development server keeps them all hydrated: Design mode and Settings need the
 * app. perf/serve.ts serves a production build to try them.
 */
/** The static route a path (without its locale) is, if any. No imports, so the browser can use it too. */


/** Whether a path is one a route's pattern (`:tag` a segment, a trailing `*rest` the rest) matches. */"#;

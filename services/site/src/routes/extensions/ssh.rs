//! Rust counterpart of the TypeScript module `romacode/services/site/src/routes/extensions/ssh.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { APIEvent } from "@solidjs/start/server"
//   import { redirect } from "@solidjs/router"
//   import { localeFromRequest, route } from "~/lib/language"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (async in the original).
pub fn GET(_event: APIEvent) {
    // return redirect(`${route(localeFromRequest(event.request), "/product")}#extensions`, 301)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// SSH is no longer listed (extension-data.ts); its old page goes to the Extensions on /product."#;

//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/component/not-found-meta.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Meta } from "@solidjs/meta"
//   import { HttpStatusCode } from "@solidjs/start"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn NotFoundMeta(_props: String /* { unavailable?: boolean } */) {
    // return (
    //     <>
    //       <HttpStatusCode code={props.unavailable ? 503 : 404} />
    //       <Meta name="robots" content="noindex,follow" />
    //     </>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Use 503 when upstream data failed to load so crawlers retry instead of dropping the URL."#;

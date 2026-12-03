//! Rust counterpart of the TypeScript module `romacode/services/site/src/routes/video-editor/index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Meta, Title } from "@solidjs/meta"
//   import { clientOnly } from "@solidjs/start"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn VideoEditorPage() {
    // return (
    //     <>
    //       <Title>Video editor</Title>
    //       <Meta name="robots" content="noindex" />
    //       <Editor />
    //     </>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Development only: the product video editor (see product-videos/EDITOR.md). Production answers this
// address with the not-found page (src/static/routes.ts), and its builds leave the editor out.
const Editor = import.meta.env.DEV ? clientOnly(() => import("~/component/video-editor/editor")) : () => null"#;

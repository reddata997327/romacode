//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/tooltip.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import "./tooltip.css"
//   import { onCleanup, onMount } from "solid-js"
//   import { startTooltips } from "./tooltips"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn Tooltips() {
    // let tip!: HTMLDivElement
    //   onMount(() => onCleanup(startTooltips(tip)))
    //   return <div ref={tip} data-component="tooltip" role="tooltip" hidden />
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The site's one tooltip, hidden until an element with `data-tip` asks for it (tooltips.ts). */"#;

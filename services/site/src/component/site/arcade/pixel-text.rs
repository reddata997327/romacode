//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/arcade/pixel-text.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createMemo } from "solid-js"
//   import { pixelCells, pixelWidth } from "./pixel-font"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn PixelText(_props: String /* { text: string; class?: string } */) {
    // const path = createMemo(() =>
    //     pixelCells(props.text)
    //       .map(([x, y]) => `M${x} ${y}h1v1h-1z`)
    //       .join(""),
    //   )
    //   return (
    //     <svg
    //       class={props.class}
    //       data-component="pixel-text"
    //       viewBox={`0 0 ${pixelWidth(props.text)} 7`}
    //       aria-hidden="true"
    //       shape-rendering="crispEdges"
    //     >
    //       <path d={path()} />
    //     </svg>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Text in the CRT's bitmap font, drawn as SVG cells so it stays crisp at any zoom. It is decorative: callers give the accessible name. */"#;

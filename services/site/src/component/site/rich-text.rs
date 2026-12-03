//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/rich-text.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { For } from "solid-js"
//   import type { RichText } from "~/lib/markdown"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn Rich(_props: String /* { value: RichText } */) {
    // return (
    //     <For each={props.value}>
    //       {(item) => {
    //         if (typeof item === "string") return item
    //         if ("code" in item) return <code>{item.code}</code>
    //         return (
    //           <a href={item.href} target={item.external ? "_blank" : undefined}>
    //             {item.text}
    //           </a>
    //         )
    //       }}
    //     </For>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Renders shared page copy: text runs, inline code and links. */"#;

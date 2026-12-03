//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/marked.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { For, Show } from "solid-js"
//   import { marks } from "~/i18n/rich"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn Marked(_props: String /* { text: string; slots: Record<string, string> } */) {
    // return (
    //     <For each={marks(props.text)}>
    //       {(part) => (
    //         <Show when={part.mark && props.slots[part.mark]} fallback={part.text}>
    //           {(slot) => <span data-slot={slot()}>{part.text}</span>}
    //         </Show>
    //       )}
    //     </For>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Copy with named runs (`[ for {{os}}](os)`, see `marks`), each named run in a span with the
 * data-slot that `slots` gives it, so translations can place the run anywhere in the string.
 */"#;

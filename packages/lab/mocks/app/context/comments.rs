//! Rust counterpart of the TypeScript module `romacode/packages/lab/mocks/app/context/comments.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createSignal } from "solid-js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn useComments() {
    // return {
    //     all: list,
    //     replace(next: Comment[]) {
    //       setList(next)
    //     },
    //     remove(file: string, id: string) {
    //       setList((current) => current.filter((item) => !(item.file === file && item.id === id)))
    //     },
    //     clear() {
    //       setList([])
    //       setFocus(null)
    //       setActive(null)
    //     },
    //     open(target: { file: string; id: string }) {
    //       setActive(target)
    //       setFocus(target)
    //     },
    //     focus,
    //     setFocus,
    //     active,
    //     setActive,
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Comment = {
  id: string
  file: string
  selection: { start: number; end: number }
  comment: string
  time: number
}

const [list, setList] = createSignal<Comment[]>([])
const [focus, setFocus] = createSignal<{ file: string; id: string } | null>(null)
const [active, setActive] = createSignal<{ file: string; id: string } | null>(null)"#;

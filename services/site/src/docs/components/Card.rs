//! Rust counterpart of the TypeScript module `romacode/services/site/src/docs/components/Card.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { JSX } from "solid-js"
//   import { latestDocs } from "../config"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn Card(_props: String /* { title: string; href: string; children?: JSX.Element } */) {
    // const href = props.href.startsWith("/") ? `${latestDocs.base.slice(0, -1)}${props.href}` : props.href
    //   return (
    //     <a data-component="docs-card" href={href}>
    //       <strong>{props.title}</strong>
    //       <div>{props.children}</div>
    //     </a>
    //   )
}

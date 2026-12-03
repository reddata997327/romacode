//! Rust counterpart of the TypeScript module `romacode/services/site/src/docs/components/CodeBlock.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { CodeFrame } from "~/component/site/code-frame"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn CodeBlock(_props: String /* { code: string; label?: string } */) {
    // return (
    //     <CodeFrame variant="code" kind="code" label={props.label ?? ""} copy={props.code}>
    //       <pre tabindex={0} data-funnel-copy="snippet">
    //         <code>{props.code}</code>
    //       </pre>
    //     </CodeFrame>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Code passed as a prop rather than fenced, in the same frame as fenced code. Copy works through client.ts."#;

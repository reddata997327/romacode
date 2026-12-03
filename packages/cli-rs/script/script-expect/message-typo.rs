//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/script/script-expect/message-typo.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Read } from "romacode:plugin"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns number).
pub fn count(_read: Read, _id: String) {
    // let parts = 0
    //   for (const message of read.messages(id)) {
    //     if (message.type === "assistant") {
    //       parts += message.contnet.length
    //     }
    //   }
    //   return parts
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// expect: Property 'contnet' does not exist
// A misspelled field of a server type: `read.messages` returns the HTTP API's `SessionMessageInfo`, so the checker
// refuses `message.contnet`, which would be `any` without the API's types in the stub."#;

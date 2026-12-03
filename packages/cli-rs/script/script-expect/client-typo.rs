//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/script/script-expect/client-typo.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { client } from "romacode:plugin"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (async in the original, returns Promise<number>).
pub fn count(_id: String) {
    // const items = await client.session.inbox.list({ sesionID: id })
    //   return items.length
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// expect: sesionID
// A misspelled field in a typed call: `client` types each operation's input with the generated client's
// fields, so the checker refuses `sesionID` in `session.inbox.list`'s input."#;

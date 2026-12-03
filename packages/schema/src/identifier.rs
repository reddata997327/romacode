//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/identifier.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn ascending() {
    // return create(false)
}
pub fn descending() {
    // return create(true)
}
pub fn create(_descending: bool, _timestamp___Date_now__: String) {
    // if (timestamp !== lastTimestamp) {
    //     lastTimestamp = timestamp
    //     counter = 0
    //   }
    //   counter++
    //
    //   const current = BigInt(timestamp) * 0x1000n + BigInt(counter)
    //   const value = descending ? ~current : current
    //   const time = Array.from({ length: 6 }, (_, index) =>
    //     Number((value >> BigInt(40 - 8 * index)) & 0xffn)
    //       .toString(16)
    //       .padStart(2, "0"),
    //   ).join("")
    //   const bytes = crypto.getRandomValues(new Uint8Array(length - 12))
    //   return time + Array.from(bytes, (byte) => chars[byte % 62]).join("")
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const length = 26
const chars = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"
let lastTimestamp = 0
let counter = 0"#;

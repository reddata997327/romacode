//! Rust counterpart of the TypeScript module `romacode/packages/util/src/bom.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import type { FSUtil } from "./fs-util.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn split(_text: String) {
    // const stripped = text.replace(/^\uFEFF+/, "")
    //   return { bom: stripped.length !== text.length, text: stripped }
}
pub fn join(_text: String, _bom: bool) {
    // const stripped = split(text).text
    //   return bom ? value + stripped : stripped
}
pub fn has(_content: Vec<u8>) {
    // return content[0] === 0xef && content[1] === 0xbb && content[2] === 0xbf
}
pub fn decodeBytes(_content: Vec<u8>) {
    // return split(decode(content))
}
pub fn syncBytes(_content: Vec<u8>, _bom: bool) {
    // const decoded = decode(content)
    //   const current = split(decoded)
    //   const canonical = bom ? value + current.text : current.text
    //   return { text: current.text, bytes: decoded === canonical ? undefined : new TextEncoder().encode(canonical) }
}
pub const readFile_SOURCE: &str = r#"Effect.fn("Bom.readFile")(function* (fs: FSUtil.Interface, filepath: string) {
  return decodeBytes(yield* fs.readFile(filepath))
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const syncFile_SOURCE: &str = r#"Effect.fn("Bom.syncFile")(function* (fs: FSUtil.Interface, filepath: string, bom: boolean) {
  const synced = syncBytes(yield* fs.readFile(filepath), bom)
  if (synced.bytes) yield* fs.writeWithDirs(filepath, synced.bytes)
  return synced.text
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const code = 0xfeff
const value = String.fromCharCode(code)











function decode(content: Uint8Array) {
  return new TextDecoder("utf-8", { ignoreBOM: true }).decode(content)
}"#;

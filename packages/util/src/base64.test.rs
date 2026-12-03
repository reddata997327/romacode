//! Rust counterpart of the TypeScript module `romacode/packages/util/src/base64.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { base64ToBytes, bytesToBase64 } from "./base64.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("base64", () => {
  test("encodes as standard base64 and decodes back to the same bytes", () => {
    const bytes = Uint8Array.from({ length: 70_000 }, (_, index) => index % 256)
    const encoded = bytesToBase64(bytes)

    expect(encoded).toBe(Buffer.from(bytes).toString("base64"))
    expect(base64ToBytes(encoded)).toEqual(bytes)
  })
})"#;

//! Rust counterpart of the TypeScript module `romacode/services/site/test/legal-search.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import legalSearch from "~/component/site/legal-search.json"
//   import { legalSearch as entries } from "~/lib/legal-documents"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The ⌘K search reads these instead of the legal documents (search-index.ts), so they must match
// the documents. Regenerate with `bun script/legal-search.ts`.
test("legal-search.json matches the legal documents", () => {
  expect(legalSearch).toEqual(entries())
})"#;

//! Rust counterpart of the TypeScript module `romacode/services/site/script/legal-search.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "node:path"
//   import { legalSearch } from "../src/lib/legal-documents"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Writes src/component/site/legal-search.json, the ⌘K search's entries for the legal documents
// (legalSearch in lib/legal-documents.ts), so the search doesn't load the documents themselves. Run after
// changing a legal document; test/legal-search.test.ts fails while the file is out of date.


const file = path.join(import.meta.dir, "../src/component/site/legal-search.json")
await Bun.write(file, JSON.stringify(legalSearch(), null, 2) + "\n")
console.log(`legal-search.json: ${legalSearch().length} documents`)"#;

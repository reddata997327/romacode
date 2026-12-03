//! Rust counterpart of the TypeScript module `romacode/packages/util/test/glob.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { Glob } from "../src/glob.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"test("a compiled matcher agrees with match", () => {
  const paths = ["a.ts", "src/b.ts", ".hidden/c.ts", "src/.d.ts", "e.js", "#notes", "src/nested/f.tsx"]
  for (const pattern of ["**/*.ts", "*.{ts,js}", "src/**", ".*/*", "#notes", "**/*.ts?(x)", "!(*.ts)"])
    for (const dot of [undefined, true, false]) {
      const matches = Glob.matcher(pattern, { dot })
      expect(paths.map(matches)).toEqual(paths.map((path) => Glob.match(pattern, path, { dot })))
    }
})"#;

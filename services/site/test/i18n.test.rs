//! Rust counterpart of the TypeScript module `romacode/services/site/test/i18n.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { checkLocale } from "~/i18n/check"
//   import { LOCALES } from "~/lib/language"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Every locale keeps the English keys and, in each translation, the English {{params}}, link ids and
// code spans (src/i18n/check.ts, which also lists what is left to translate).
for (const locale of LOCALES.slice(1) as Exclude<(typeof LOCALES)[number], "en">[]) {
  test(`${locale} matches the English keys, params, link ids and code spans`, async () => {
    expect((await checkLocale(locale)).errors).toEqual([])
  })
}

test("dictionary-backed page copy needs only the dictionary stamp", async () => {
  const report = await checkLocale("ja")
  const question = "content:download.faq.items.what-is-romacode.question"
  expect(report.untranslated).not.toContain(question)
  expect(report.stamps).not.toHaveProperty(question)
  expect(report.stamps["home.faq.q1"]).toBeDefined()
})"#;

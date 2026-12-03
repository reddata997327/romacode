//! Rust counterpart of the TypeScript module `romacode/services/site/test/rich.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { gap, sentenceGap, stop } from "~/i18n/rich"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// gap and stop pick spacing and punctuation from the text's script; sentenceGap looks for a
// full-width sentence stop. Full-width ！ must count as CJK text for all three.
const cases = [
  { text: "你好！", want: { gap: "", stop: "。", sentenceGap: "" } },
  { text: "你好！ ", want: { gap: "", stop: "。", sentenceGap: "" } },
  { text: "你好", want: { gap: "", stop: "。", sentenceGap: " " } },
  { text: "Hello.", want: { gap: " ", stop: ".", sentenceGap: " " } },
  { text: "Hello", want: { gap: " ", stop: ".", sentenceGap: " " } },
]

for (const { text, want } of cases) {
  test(`${JSON.stringify(text)} picks its script's spacing and stop`, () => {
    expect(gap(text)).toBe(want.gap)
    expect(stop(text)).toBe(want.stop)
    expect(sentenceGap(text)).toBe(want.sentenceGap)
  })
}"#;

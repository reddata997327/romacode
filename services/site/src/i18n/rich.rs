//! Rust counterpart of the TypeScript module `romacode/services/site/src/i18n/rich.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Inline, RichText } from "~/lib/markdown"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns RichText).
pub fn rich(_text: String, _links: String /* Record<string */, _string_____href__string__external__true___: String) {
    // return text.split(/(\[[^\]]+\]\(\w+\))/).flatMap((part): Inline[] => {
    //     const match = part.match(/^\[([^\]]+)\]\((\w+)\)$/)
    //     if (!match) return part ? [part] : []
    //     const link = links[match[2]]
    //     if (link === undefined) return [match[1]]
    //     if (typeof link === "string") return [{ text: match[1], href: link }]
    //     return [{ text: match[1], href: link.href, external: true }]
    //   })
}
// Original TypeScript signature (returns ).
pub fn marks(_text: String) {
    // text: string; mark?: string
}
pub fn joinSentences(_parts: Vec<String /* readonly string */>) {
    // return parts.reduce((text, part) => (text === "" ? part : `${text}${sentenceGap(text)}${part}`), "")
}
pub fn sentenceGap(_text: String) {
    // return /[。！？．」』）]$/.test(text.trim()) ? "" : " "
}
pub fn gap(_text: String) {
    // return cjk.test(text.trim()) ? "" : " "
}
pub fn stop(_text: String) {
    // return cjk.test(text.trim()) ? "。" : "."
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Turns copy with Markdown-style links into rich text: `[MCP servers](mcp)` becomes a link to
 * `links.mcp`. Translations keep each `(id)` and may move the links anywhere in the sentence.
 */


/**
 * Splits copy into runs, with `[text](mark)` runs named: `"Download[ for {{os}}](os)"` gives
 * "Download" and " for macOS" marked `os`, which the page can hide or style. Translations keep each
 * `(mark)` and may move it anywhere in the string.
 */
[] {
  return text.split(/(\[[^\]]+\]\(\w+\))/).flatMap((part) => {
    const match = part.match(/^\[([^\]]+)\]\((\w+)\)$/)
    if (!match) return part ? [{ text: part }] : []
    return [{ text: match[1], mark: match[2] }]
  })
}

/** Joins sentences with a space, or with none after a full-width stop (Chinese and Japanese). */


/** The space between two sentences: none after a full-width stop such as 。 or ！. */


/** Text that ends in CJK script or punctuation. */
const cjk = /[\u3000-\u303f\u3040-\u30ff\u3400-\u9fff\uff00-\uffef]$/

/** No space before a link that continues a CJK sentence, a space elsewhere. */


/** The sentence stop the text's script uses: 。 after CJK, . elsewhere. */"#;

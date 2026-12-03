//! Rust counterpart of the TypeScript module `romacode/services/site/src/docs/lib/heading-structure.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn headingDepths(_source: String) {
    // const body = source.replace(/^---\r?\n[\s\S]*?\r?\n---(?:\r?\n|$)/, "")
    //   const depths: number[] = []
    //   let fenced = false
    //   for (const line of body.split(/\r?\n/)) {
    //     if (/^\s*(```|~~~)/.test(line)) {
    //       fenced = !fenced
    //       continue
    //     }
    //     if (fenced) continue
    //     const heading = /^(#{1,6})\s+\S/.exec(line)
    //     if (heading) depths.push(heading[1].length)
    //   }
    //   ret
}
pub fn sameHeadingStructure(_english: Vec<String /* readonly number */>, _translated: Vec<String /* readonly number */>) {
    // return english.length === translated.length && english.every((depth, index) => depth === translated[index])
}
pub fn currentTranslation(_module: T) {
    // return module?.stale ? undefined : module
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * A page's heading structure, for translations: the depths of its headings in source order. A
 * translated page reuses the English ids by position (rehype-headings.ts), so a translation whose
 * headings were added, removed or reordered would put anchors on the wrong sections. The build
 * compares this sequence and treats such a translation as stale: the page falls back to English
 * until it is brought back in line.
 */
rn depths
}

/** True when a translation has the English page's headings, in the same order and at the same depths. */


/** A loaded translation, or undefined when it is stale: its page then shows the English fallback. */"#;

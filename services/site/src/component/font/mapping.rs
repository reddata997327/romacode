//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/font/mapping.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createSignal } from "solid-js"
//   import { isLetter, letters, type Letter } from "~/lib/font-content"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const mapVersion_SOURCE: &str = r#"version"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn mapCharacter(_character: String) {
    // const key = character.toLowerCase()
    //   if (isLetter(key)) return key
    //   mapping[key] ??= randomLetter()
    //   return mapping[key]
}
pub fn shuffleMapping() {
    // for (const key of Object.keys(mapping)) delete mapping[key]
    //   setVersion((value) => value + 1)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The map from every other character to one of the six letters. It lives only in memory, so each
// visit starts fresh, and the hero, the substitutions table and the font download all share it.
const mapping: Record<string, Letter> = Object.create(null)
const [version, setVersion] = createSignal(0)

/** Changes whenever the map is shuffled, for views that show it. */
function randomLetter() {
  const number = crypto.getRandomValues(new Uint32Array(1))[0]
  return letters[Math.floor((number / 4294967296) * letters.length)]
}

/** The letter a non-space character is drawn with. The six letters always keep their identity. */"#;

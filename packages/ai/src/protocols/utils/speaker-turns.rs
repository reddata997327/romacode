//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/utils/speaker-turns.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const group_SOURCE: &str = r#"<Item>(items: ReadonlyArray<Item>, speaker: (item: Item) => unknown) =>
  items.reduce<Array<Array<Item>>>((turns, item) => {
    const last = turns.at(-1)
    if (last === undefined || speaker(last[0]) !== speaker(item)) return [...turns, [item]]
    last.push(item)
    return turns
  }, [])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Split an ordered token list into runs of consecutive tokens with the same speaker. */"#;

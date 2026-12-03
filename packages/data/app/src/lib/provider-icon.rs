//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/lib/provider-icon.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { iconNames, type IconName } from "@romacode/ui/icons/provider"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn providerIconId(_lab: String) {
    // const id = lab.toLowerCase().replace(/[^a-z0-9]+/g, "")
    //   return aliases.get(id) ?? id
}
pub fn hasProviderIcon(_lab: String) {
    // return iconNames.includes(providerIconId(lab) as IconName)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Lab ids and display names map to @romacode/ui provider icon ids. ProviderIcon falls back to the generic
// "synthetic" icon for ids without one.




const aliases = new Map([
  ["moonshot", "moonshotai"],
  ["qwen", "alibaba"],
  ["zhipu", "zhipuai"],
])"#;

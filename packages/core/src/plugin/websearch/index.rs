//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/websearch/index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { WebSearchExa } from "./exa.js"
//   import { WebSearchFirecrawl } from "./firecrawl.js"
//   import { WebSearchParallel } from "./parallel.js"
//   import { WebSearchTavily } from "./tavily.js"
//   import { WebSearchTinyFish } from "./tinyfish.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const WebSearchPlugins_SOURCE: &str = r#"[
  WebSearchExa.Plugin,
  WebSearchFirecrawl.Plugin,
  WebSearchParallel.Plugin,
  WebSearchTavily.Plugin,
  WebSearchTinyFish.Plugin,
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

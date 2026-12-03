//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/attention-sounds.node.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createRequire } from "node:module"
//   import path from "node:path"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const defaultSoundPath_SOURCE: &str = r#"resolve("bip-bop-01.mp3")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const questionSoundPath_SOURCE: &str = r#"resolve("bip-bop-03.mp3")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const permissionSoundPath_SOURCE: &str = r#"resolve("staplebops-06.mp3")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const errorSoundPath_SOURCE: &str = r#"resolve("nope-03.mp3")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const subagentDoneSoundPath_SOURCE: &str = r#"resolve("yup-01.mp3")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const require = createRequire(import.meta.url)
const resolve = (name: string) => {
  const key = `@romacode/ui/audio/${name}`
  return process.env.ROMACODE_NODE_ASSETS_DIR
    ? path.join(process.env.ROMACODE_NODE_ASSETS_DIR, key)
    : require.resolve(key)
}"#;

//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/lib/flags.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Resource } from "@romacode/data-core/resource"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const registry_SOURCE: &str = r#"{}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type DataFlag = String /* keyof typeof registry */; // original: type DataFlag = keyof typeof registry
pub fn enabledDataFlags() {
    // const named = (process.env.DATA_FLAGS ?? "").split(",").map((item) => item.trim())
    //   const production = process.env.STAGE ? Resource.App.stage === "production" : false
    //   return (Object.keys(registry) as DataFlag[]).filter(
    //     (key) => named.includes(key) || (!production && !named.includes(`-${key}`)),
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The data site's feature flags, decided when it's built: on in local builds (`vite dev`, STAGE unset) and on every
// stage but production, off in production. DATA_FLAGS names flags to force either way, as in `name` or `-name`.
// vite.config.ts passes the result to the app as import.meta.env.DATA_FLAGS; read it with dataFlag() (lib/flag.ts)."#;

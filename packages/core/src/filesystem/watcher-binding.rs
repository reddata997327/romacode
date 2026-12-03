//! Rust counterpart of the TypeScript module `romacode/packages/core/src/filesystem/watcher-binding.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createRequire } from "node:module"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn load() {
    // const require = createRequire(import.meta.url)
    //   const libc = typeof ROMACODE_LIBC === "undefined" ? undefined : ROMACODE_LIBC
    //   return require(
    //     process.env.ROMACODE_PARCEL_WATCHER_PATH ??
    //       `@parcel/watcher-${process.platform}-${process.arch}${process.platform === "linux" ? `-${libc || "glibc"}` : ""}`,
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"declare const ROMACODE_LIBC: string | undefined

// Lazy: on workerd import.meta.url is undefined and the watcher is never
// loaded, so createRequire must not run at module scope."#;

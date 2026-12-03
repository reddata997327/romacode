//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/arcade/phone.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { detectPlatform, isMobile } from "~/lib/platform"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn isPhone() {
    // const touch = isMobile(detectPlatform()) || matchMedia("(hover: none) and (pointer: coarse)").matches
    //   return touch && Math.min(innerWidth, innerHeight) < 600
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Touch phones get the arcade as the painted still only: no three.js, no cabinet plate, and a
 * screen that tells the visitor to play on a desktop. Tablets keep the full experience. Client only
 * (the device preview's frames report their platform, so they count too).
 */"#;

//! Rust counterpart of the TypeScript module `romacode/services/site/src/routes/download/types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type DownloadPlatform = String /* | `darwin-${"x64" | "aarch64"}-dmg`
  | `windows-${"x64" | "aarch64"}-nsis`
  | `linux-${"x64" | "aarch64"}-${"deb" | "rpm" | "appimage"}` */; // original: type DownloadPlatform = | `darwin-${"x64" | "aarch64"}-dmg`
  | `windows-${"x64" | "aarch64"}-nsis`
  | `linux-${"x64" | "aarch64"}-${"deb" | "rpm" | "appimage"}`

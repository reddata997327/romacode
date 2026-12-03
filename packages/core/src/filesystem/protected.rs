//! Rust counterpart of the TypeScript module `romacode/packages/core/src/filesystem/protected.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import os from "os"
//   import path from "path"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn isHome(_directory: String) {
    // return path.resolve(directory) === path.resolve(home)
}
// Original TypeScript signature (returns ReadonlySet<string>).
pub fn names() {
    // if (process.platform === "darwin") return new Set(DARWIN_HOME)
    //   if (process.platform === "win32") return new Set(WIN32_HOME)
    //   return new Set()
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const home = os.homedir()



const DARWIN_HOME = [
  "Music",
  "Pictures",
  "Movies",
  "Downloads",
  "Desktop",
  "Documents",
  "Public",
  "Applications",
  "Library",
]

const WIN32_HOME = ["AppData", "Downloads", "Desktop", "Documents", "Pictures", "Music", "Videos", "OneDrive"]

/** Directory basenames to skip when scanning the home directory. */"#;

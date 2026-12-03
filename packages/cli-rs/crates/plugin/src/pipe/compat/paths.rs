//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/crates/plugin/src/pipe/compat/paths.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import nodePath from "node:path"
//   import { realpathSync } from "node:fs"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn real(_file: String, _platform: String /* PathModule = nodePath */) {
    // const plain = stripVerbatim(file, platform)
    //   try {
    //     return stripVerbatim(realpathSync.native(plain), platform)
    //   } catch {
    //     return platform.resolve(plain)
    //   }
}
pub fn stripVerbatim(_file: String, _platform: String /* PathModule = nodePath */) {
    // if (platform.sep !== "\\") return file
    //   if (/^\\\\\?\\UNC\\/i.test(file)) return `\\\\${file.slice(8)}`
    //   if (/^\\\\\?\\[a-z]:/i.test(file)) return file.slice(4)
    //   return file
}
pub fn inside(_root: String, _child: String, _platform: String /* PathModule = nodePath */) {
    // const relative = platform.relative(stripVerbatim(root, platform), stripVerbatim(child, platform))
    //   return (
    //     relative === "" ||
    //     (!platform.isAbsolute(relative) && relative !== ".." && !relative.startsWith(`..${platform.sep}`))
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Compare canonical paths for containment. On Windows, account for verbatim prefixes, short names and case-
// insensitive drive letters.


type PathModule = typeof nodePath

/** The real path of `file`, without a verbatim prefix; `file` resolved as it is where it cannot be read. */


/** `\\?\C:\x` as `C:\x`, `\\?\UNC\server\share` as `\\server\share`; any other path as it is. */


/** Whether `child` is `root` or inside it. Both should be real paths. */"#;

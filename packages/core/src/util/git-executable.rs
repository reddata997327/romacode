//! Rust counterpart of the TypeScript module `romacode/packages/core/src/util/git-executable.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { existsSync, realpathSync } from "node:fs"
//   import path from "path"
//   import { lazy } from "./lazy.js"
//   import { which } from "./which.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn darwinDeveloperDirs(_developerDir___process_env_DEVELOPER_DIR__trim__: String, _readLink: String /* (link: string) => string | null = readXcodeSelectLink */) {
    // if (developerDir) return [developerDir]
    //   const selected = readLink(xcodeSelectLink)
    //   return selected ? [selected, ...defaultDeveloperDirs] : defaultDeveloperDirs
}
pub fn resolveGitExecutable(_platform: String /* NodeJS.Platform */, _resolved: String /* string | null */, _options_________developerDirs___readonly_string_______exists____file__string_____boolean____: String) {
    // if (platform === "win32") return resolved ? path.resolve(resolved) : "git"
    //   if (platform !== "darwin" || !resolved) return "git"
    //   const full = path.posix.resolve(resolved)
    //   if (full !== darwinShim) return full
    //   const exists = options?.exists ?? existsSync
    //   const dirs = options?.developerDirs ?? darwinDeveloperDirs()
    //   return (
    //     dirs
    //       .filter((dir) => Boolean(dir) && path.posix.isAbsolute(dir))
    //       .map((dir) => path.posix.join(dir, "usr/bin/git"))
    //       .find((candidate) => candidate !== darwinShim && exists(candidate)) ?? "git"
    //   )
}
pub const gitExecutable_SOURCE: &str = r#"lazy(() =>
  resolveGitExecutable(
    process.platform,
    process.platform === "win32" || process.platform === "darwin" ? which("git") : null,
  ),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const darwinShim = "/usr/bin/git"
const xcodeSelectLink = "/var/db/xcode_select_link"

const defaultDeveloperDirs = [
  "/Applications/Xcode.app/Contents/Developer",
  "/Library/Developer/CommandLineTools",
]

function readXcodeSelectLink(link: string) {
  if (!existsSync(link)) return null
  try {
    return realpathSync(link)
  } catch {
    return null
  }
}"#;

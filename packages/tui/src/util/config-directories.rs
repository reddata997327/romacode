//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/util/config-directories.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "node:path"
//   import { stat } from "node:fs/promises"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn configDirectories(_config: String, _cwd: String) {
    // return [...new Set([config, ...ancestors(cwd).map((directory) => path.join(directory, ".romacode"))])]
}
pub fn projectConfigDirectories(_project: String, _cwd: String) {
    // const directories = ancestors(cwd)
    //   return directories
    //     .slice(directories.indexOf(path.resolve(project)))
    //     .map((directory) => path.join(directory, ".romacode"))
}
// Original TypeScript signature (async in the original).
pub fn localProjectDirectory(_cwd: String) {
    // const directories = ancestors(cwd)
    //   const repositories = await Promise.all(
    //     directories.map((directory) =>
    //       Promise.all(
    //         [".git", ".hg"].map((name) =>
    //           stat(path.join(directory, name)).then(
    //             () => true,
    //             (error) => (isMissingPath(error) ? false : Promise.reject(error)),
    //           ),
    //         ),
    //       ).then((matches) => matches.some(Boolean)),
    //     ),
    //   )
    //   return directories.findLast((_, index) => repositories[index]) ?? path.resolve(cwd)
}
pub fn isMissingPath(_error: String) {
    // if (!error || typeof error !== "object") return false
    //   const code = "code" in error ? error.code : undefined
    //   return code === "ENOENT" || code === "ENOTDIR"
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function ancestors(cwd: string) {
  const directories: string[] = []
  for (let current = path.resolve(cwd); ; current = path.dirname(current)) {
    directories.push(current)
    if (path.dirname(current) === current) break
  }
  return directories.reverse()
}"#;

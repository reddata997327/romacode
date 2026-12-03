//! Rust counterpart of the TypeScript module `romacode/packages/core/src/util/which.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import whichPkg from "which"
//   import path from "path"
//   import { existsSync, lstatSync } from "fs"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn which(_cmd: String, _env: String /* NodeJS.ProcessEnv */, _bin: String) {
    // const base = env?.PATH ?? env?.Path ?? process.env.PATH ?? process.env.Path ?? ""
    //   const full = base && bin ? base + path.delimiter + bin : base || bin
    //   return (
    //     whichPkg.sync(cmd, {
    //       nothrow: true,
    //       path: full,
    //       pathExt: env?.PATHEXT ?? env?.PathExt ?? process.env.PATHEXT ?? process.env.PathExt,
    //     }) ?? appExecutionAlias(cmd, full)
    //   )
}
pub fn isAppExecutionAlias(_file: String) {
    // return (
    //     process.platform === "win32" &&
    //     lstatSync(file, { throwIfNoEntry: false })?.isSymbolicLink() === true &&
    //     existsSync(file)
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Microsoft Store apps, such as PowerShell 7, put app execution aliases in WindowsApps on PATH. They launch like
// any executable, but stat rejects them with EACCES, so `which` skips them.


function appExecutionAlias(cmd: string, search: string | undefined) {
  if (process.platform !== "win32" || !search || path.win32.dirname(cmd) !== ".") return null
  const name = path.win32.extname(cmd).toLowerCase() === ".exe" ? cmd : cmd + ".exe"
  return (
    search
      .split(path.win32.delimiter)
      .filter(Boolean)
      .map((dir) => path.win32.join(dir.replace(/^"(.*)"$/, "$1"), name))
      .find(isAppExecutionAlias) ?? null
  )
}"#;

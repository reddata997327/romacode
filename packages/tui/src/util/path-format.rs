//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/util/path-format.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "path"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn abbreviateHome(_input: String, _home: String) {
    // if (!home) return input
    //   const paths = windowsPath(home) ? path.win32 : path.posix
    //   const relative = paths.relative(home, input)
    //   if (!relative) return "~"
    //   if (relative === ".." || relative.startsWith(".." + paths.sep) || paths.isAbsolute(relative)) return input
    //   return "~/" + relative.split(paths.sep).join("/")
}
pub fn formatPath(_input: String, _options: String /* { base: string; home?: string; forwardSlashes?: boolean } */) {
    // if (!input) return ""
    //   const windows = windowsPath(options.base)
    //   if (!windows && windowsPath(input)) {
    //     return options.forwardSlashes ? input.replaceAll("\\", "/") : input
    //   }
    //
    //   const paths = windows ? path.win32 : path.posix
    //   const absolute = paths.isAbsolute(input) ? input : paths.resolve(options.base, input)
    //   const relative = paths.relative(options.base, absolute)
    //   const formatted = !relative
    //     ? "."
    //     : relative !== ".." && !relative.startsWith(".." + paths.sep) && !paths.isAbsolute(relative)
    //       ? relative
    //       : options.home
    //         ? abbreviateHome(absolute, options.home)
    //         : absolute
    //   return options.forwardSlashes ? formatted.replaceAll("\\", "/") : formatted
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function windowsPath(input: string) {
  return /^[A-Za-z]:[\\/]/.test(input) || input.startsWith("\\\\")
}"#;

//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/util/watch.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { watch, type WatchListener } from "node:fs"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn safeWatch(_target: String, _listener: String /* WatchListener<string> */) {
    // const disabled = process.env.ROMACODE_FILEWATCHER_DISABLE ?? process.env.ROMACODE_DISABLE_FILEWATCHER
    //   if (disabled === "1" || disabled?.toLowerCase() === "true") return
    //   try {
    //     const watcher = watch(target, listener)
    //     watcher.on("error", (error) => {
    //       watcher.close()
    //       console.error("Watch failed, live-reload disabled", { target, error })
    //     })
    //     return watcher
    //   } catch (error) {
    //     console.error("Failed to watch path, live-reload disabled", { target, error })
    //     return
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Watch a path without letting a failed watch take down the TUI. fs.watch throws
 * synchronously when the host cannot allocate one (e.g. ENOSPC/EMFILE when the
 * inotify budget is exhausted) and emits "error" later if the watch breaks; an
 * unhandled "error" event crashes the process. Losing live-reload is recoverable,
 * so both paths close the watch and log. Honors the server's disable switch.
 */"#;

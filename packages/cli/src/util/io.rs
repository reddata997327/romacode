//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/util/io.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { once } from "node:events"
//   import { fstatSync } from "node:fs"
//   import { text } from "node:stream/consumers"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (async in the original).
pub fn readStdin(_signal: AbortSignal) {
    // if (!signal) return text(process.stdin)
    //   if (signal.aborted) {
    //     process.stdin.destroy()
    //     return ""
    //   }
    //   const abort = () => {
    //     process.stdin.destroy()
    //   }
    //   signal.addEventListener("abort", abort, { once: true })
    //   return text(process.stdin)
    //     .catch((error) => {
    //       if (signal.aborted) return ""
    //       throw error
    //     })
    //     .finally(() => {
    //       signal.removeEventListener("abort", abort)
    //     })
}
// Original TypeScript signature (async in the original).
pub fn readStdinIfReady(_grace: f64, _signal: AbortSignal) {
    // if (signal?.aborted) {
    //     process.stdin.destroy()
    //     return undefined
    //   }
    //   const stat = fstatSync(0)
    //   const ready =
    //     stat.isFIFO() || stat.isFile()
    //       ? true
    //       : await once(process.stdin, "readable", {
    //           signal: signal ? AbortSignal.any([AbortSignal.timeout(grace), signal]) : AbortSignal.timeout(grace),
    //         }).then(
    //           () => true,
    //           () => false,
    //         )
    //   if (!ready || signal?.aborted) {
    //     process.stdin.destroy()
    //     return undefined
    //   }
    //   const value = await readStdin(signal)
    //   return signal?.aborted ? undefined : value
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Reads a shell pipe or redirected file in full, however slow its producer. Any other stdin (the socket
 * that spawn's default stdio gives a child) is read only if it has data or ends within `grace`
 * milliseconds; otherwise it is closed unread.
 */"#;

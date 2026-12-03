//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/ui/prompt.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { cancel, isCancel, log, outro } from "@clack/prompts"
//   import { Effect } from "effect"
//   import { errorMessage } from "../util/error"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn prompt(_run: String /* (signal: AbortSignal) => Promise<A | symbol> */) {
    // return Effect.tryPromise({ try: run, catch: (cause) => cause }).pipe(
    //     Effect.flatMap((value) => (isCancel(value) ? Effect.fail(cancelled) : Effect.succeed(value))),
    //   )
}
pub fn requireInteractive(_message: String) {
    // if (process.stdin.isTTY && process.stdout.isTTY) return Effect.void
    //   return Effect.fail(new Error(message))
}
pub const openUrl_SOURCE: &str = r#"Effect.fn("cli.prompt.open-url")(function* (url: string) {
  const browser = yield* Effect.promise(() => import("@romacode/util/open"))
  // Best effort: headless environments may lack a browser opener, and the caller already printed the URL.
  yield* Effect.tryPromise(() => browser.openUrl(url)).pipe(Effect.ignore)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn handlePromptErrors(_effect: String /* Effect.Effect<A */, _E: String, _R_: String) {
    // return effect.pipe(
    //     Effect.onInterrupt(() => Effect.sync(() => cancel("Cancelled"))),
    //     Effect.catchIf(
    //       (error) => error === cancelled,
    //       () =>
    //         Effect.sync(() => {
    //           cancel("Cancelled")
    //           process.exitCode = 130
    //         }),
    //     ),
    //     Effect.catch((error) =>
    //       Effect.sync(() => {
    //         log.error(errorMessage(error))
    //         outro("Failed")
    //         process.exitCode = 1
    //       }),
    //     ),
    //   )
}

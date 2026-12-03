//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/console-stub.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { install } from "./console-api"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const liteQuitKey: &str = "romacode-lite-quit";
pub fn installConsoleStub() {
    // if (Object.hasOwn(window, "romacode")) return
    //   let loading: Promise<ReturnType<typeof install>> | undefined
    //   const load = () =>
    //     (loading ??= import("./console-api").then((module) => {
    //       delete (window as { romacode?: unknown }).romacode
    //       return module.install()
    //     }))
    //   let greeted = false
    //   const greet = () =>
    //     void load().then((loaded) => {
    //       if (greeted) return
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Set when a visitor quits Romacode Lite: it no longer starts on its own in this browser until romacode.try(). */
/**
 * window.romacode before anyone uses it: one line in the console, and a getter that loads the console
 * API (console-api.ts) the first time `romacode` is read there. Until it has loaded, a call on any
 * path (romacode.help(), romacode.install.pick()) waits for it, so the first command typed works.
 * On desktop, Text.js's onConsoleIntent also starts Romacode Lite once the visitor shows they want
 * the console (console-api.ts).
 */
  greeted = true
      loaded.greet()
    })
  const later = (path: string[]): unknown =>
    new Proxy(() => {}, {
      // Never a thenable, so `await romacode` doesn't wait forever.
      get: (_, key) => (typeof key === "string" && key !== "then" ? later([...path, key]) : undefined),
      apply: (_, __, args: unknown[]) =>
        load().then((loaded) =>
          (
            path.reduce<unknown>((object, key) => (object as Record<string, unknown>)[key], loaded.api) as (
              ...args: unknown[]
            ) => unknown
          )(...args),
        ),
    })
  Object.defineProperty(window, "romacode", {
    configurable: true,
    get: () => {
      greet()
      return later([])
    },
  })
  console.log("Type romacode to install, download or try Romacode from here.")
  if (matchMedia("(hover: none) and (pointer: coarse)").matches || localStorage.getItem(liteQuitKey)) return
  void import("@textjs/core/experimental").then((textjs) =>
    textjs.onConsoleIntent(
      // Settings › Other › Console API removes window.romacode when it's turned off, and Lite may have
      // been started by hand and quit since this page loaded. If Lite can't load, the greeting shows.
      (event) =>
        Object.hasOwn(window, "romacode") &&
        !localStorage.getItem(liteQuitKey) &&
        void load().then((loaded) => loaded.startLite(event.reason).catch(greet)),
      { engageSelector: false },
    ),
    () => undefined,
  )
}"#;

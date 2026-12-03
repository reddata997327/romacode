//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/gui/browser.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Contract } from "./core.js"
//   import type { Brand } from "effect"
//   import type { SessionRef } from "./host-apis.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ExperimentalBrowserTab = String /* string & Brand.Brand<"ExperimentalBrowserTab"> */; // original: type ExperimentalBrowserTab = string & Brand.Brand<"ExperimentalBrowserTab">
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Browser {
    pub experimental: String /* { */,
}
pub const Browser_SOURCE: &str = r#"Contract.define<Browser, "browser">("browser")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Experimental: an opaque close right, not an agent or layout tab ID. May change without compatibility guarantees. */
/** What the built-in browser offers other plugins: a session's desktop browser pane. Read it with `ctx.use(Browser)`. */

  /**
   * Opens a workspace file as a browser tab. Local tabs display file: addresses and remote tabs display workspace: addresses. Check `canOpen(session, path)` first.
   *
   * @param session - The session whose pane opens it.
   * @param path - The workspace-relative file path.
   */
  openFile(session: SessionRef, path: string): void
}

/** The browser plugin provides this on desktop. Inactive on web or while the plugin is off. */"#;

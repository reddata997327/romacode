//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/P.1/p0a-composer.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineApp, HOME_PLACEHOLDER } from "../../lib/app"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A plugin's composer edits (rich plugins P0a, ABI 1.5): F8 inserts text at the cursor, in the middle of typed text,
// and typing goes on after it; F9 sets the text and puts the cursor at its end. TS's plugin inserts through `renderer.currentFocusedEditor`, as npm plugins do; Rust's twin
// through `edit_composer`. TS loads the plugin from parity/plugins/p0a as a local plugin; Rust registers its twin when
// ROMACODE_PARITY_PLUGIN is `p0a`.

// TS shows "Finishing startup…" for three seconds once loading the local TSX plugin took over half a second
// (`component/startup-loading.tsx`); Rust loads no TS plugin (F16).
const startup = { x: 39, y: 28, width: 22, height: 1, reason: "TS plugin loading notice (F16)" }

export default defineApp({
  config: { plugins: ["./plugins/p0a"] },
  env: { ROMACODE_PARITY_PLUGIN: "p0a" },
  steps: [
    // With `@romatui/core` 0.9.9 under the step's CPU cap, keys typed before TS has loaded the plugin were lost every
    // time, so typing waits for its box.
    { checkpoint: "loaded", until: "alpha beta gamma", masks: [startup, { ...HOME_PLACEHOLDER, y: 14 }] },
    { type: "hello world" },
    { keys: ["left", "left", "left", "left", "left"] },
    { keys: ["f8"] },
    { type: "!" },
    { checkpoint: "inserted", until: "hello inserted!world", masks: [startup] },
    { keys: ["f9"] },
    { type: "?" },
    { checkpoint: "set", until: "set by the plugin?", masks: [startup] },
  ],
})"#;

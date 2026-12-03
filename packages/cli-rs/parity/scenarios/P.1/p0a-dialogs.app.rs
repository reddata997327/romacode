//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/P.1/p0a-dialogs.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineApp } from "../../lib/app"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A plugin's confirm and alert, and its styled box (rich plugins P0a, ABI 1.5): the box sits in home.footer, F6 asks
// a confirm whose answer toasts, enter confirming and escape cancelling, and F7 shows an alert that toasts once escape
// closes it. TS loads the plugin from
// parity/plugins/p0a as a local plugin; Rust registers its twin when ROMACODE_PARITY_PLUGIN is `p0a`.

// The composer's placeholder example is random in TS and Rust. A dialog covers it but for "Ask".
const placeholder = { x: 16, y: 14, width: 84, height: 1, reason: "the placeholder example: random in TS and Rust" }
// TS shows "Finishing startup…" for three seconds once loading the local TSX plugin took over half a second
// (`component/startup-loading.tsx`); Rust loads no TS plugin (F16).
const startup = { x: 39, y: 28, width: 22, height: 1, reason: "TS plugin loading notice (F16)" }

export default defineApp({
  config: { plugins: ["./plugins/p0a"] },
  env: { ROMACODE_PARITY_PLUGIN: "p0a" },
  steps: [
    { checkpoint: "home", until: "p0a", masks: [placeholder, startup] },
    { keys: ["f6"] },
    { checkpoint: "confirm", until: "Delete the draft?", masks: [startup] },
    { keys: ["return"] },
    { checkpoint: "confirmed", until: "answered true", masks: [placeholder, startup] },
    { keys: ["f7"] },
    { checkpoint: "alert", until: "Heads up", masks: [startup] },
    { keys: ["escape"] },
    { checkpoint: "alerted", until: "alert closed", masks: [placeholder, startup] },
    { keys: ["f6"] },
    { keys: ["escape"] },
    { checkpoint: "cancelled", until: "answered false", masks: [placeholder, startup] },
  ],
})"#;

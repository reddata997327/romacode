//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/E.20/working-directory.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineApp, HOME_PLACEHOLDER } from "../../lib/app"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The working directory dialog (DLG42, T23): a click on the prompt footer's location opens "Working directory"
// with "Copy path", "Open folder", and "Workspaces" (`ui/working-directory-actions.tsx`). Escape closes it. No
// option is chosen: copying and opening reach the system, which the Rust tests cover with a sink.

export default defineApp({
  config: { experimental: { "new-designs": true } },
  steps: [
    {
      checkpoint: "home",
      until: "/tmp/romacode/packages/tui:main",
      masks: [HOME_PLACEHOLDER],
    },
    { click: [16, 20] },
    {
      checkpoint: "dialog",
      until: "Working directory",
      masks: [HOME_PLACEHOLDER],
    },
    { keys: ["escape"] },
    { checkpoint: "closed", masks: [HOME_PLACEHOLDER] },
  ],
})"#;

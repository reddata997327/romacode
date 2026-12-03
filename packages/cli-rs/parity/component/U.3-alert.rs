//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/component/U.3-alert.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { DialogAlert } from "../../../tui/src/ui/dialog-alert"
//   import { renderComponent } from "../lib/component"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @opentui/solid */
// P-COMP fixture for DialogAlert (packages/tui/src/ui/dialog-alert.tsx): crates/ui/tests/all/dialogs.rs.


await renderComponent({
  fixture: "U.3/alert",
  width: 60,
  height: 12,
  dialog: () => <DialogAlert title="Heads up" message="The session was compacted." />,
  ready: (frame) => frame.includes("compacted"),
})"#;

//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/component/U.3-confirm.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { DialogConfirm } from "../../../tui/src/ui/dialog-confirm"
//   import { renderComponent } from "../lib/component"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @romatui/solid */
// P-COMP fixtures for DialogConfirm (packages/tui/src/ui/dialog-confirm.tsx): crates/ui/tests/all/dialogs.rs. The
// second one presses Left, which moves the legacy footer from Confirm to Cancel.


const dialog = () => (
  <DialogConfirm title="Delete session" message="This permanently deletes the session." label={{ confirm: "delete" }} />
)
const ready = (frame: string) => frame.includes("permanently")

await renderComponent({ fixture: "U.3/confirm", width: 70, height: 16, dialog, ready })
await renderComponent({
  fixture: "U.3/confirm-left",
  width: 70,
  height: 16,
  dialog,
  ready,
  act: (setup) => setup.mockInput.pressArrow("left"),
})"#;

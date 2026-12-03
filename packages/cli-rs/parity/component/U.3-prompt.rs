//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/component/U.3-prompt.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { DialogPrompt } from "../../../tui/src/ui/dialog-prompt"
//   import { renderComponent } from "../lib/component"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @opentui/solid */
// P-COMP fixtures for DialogPrompt (packages/tui/src/ui/dialog-prompt.tsx): crates/ui/tests/all/dialogs.rs. With a
// value and an action, empty with its placeholder, and busy.


const base = { width: 70, height: 16 }

await renderComponent({
  ...base,
  fixture: "U.3/prompt",
  dialog: () => (
    <DialogPrompt
      title="Rename session"
      value="My session"
      actions={[{ title: "generate", command: "dialog.worktree.generate", onTrigger: () => {} }]}
    />
  ),
  ready: (frame) => frame.includes("My session"),
})

await renderComponent({
  ...base,
  fixture: "U.3/prompt-empty",
  dialog: () => <DialogPrompt title="Worktree name" placeholder="feature-branch" />,
  ready: (frame) => frame.includes("feature-branch"),
})

await renderComponent({
  ...base,
  fixture: "U.3/prompt-busy",
  dialog: () => <DialogPrompt title="Connecting" value="token" busy busyText="Checking…" />,
  ready: (frame) => frame.includes("Checking…"),
})"#;

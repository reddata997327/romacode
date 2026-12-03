//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/component/H.1-box.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { renderComponent } from "../lib/component"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @opentui/solid */
// P-COMP fixture of plain OpenTUI elements with explicit colors, the cross-language check of the harness:
// crates/parity/tests/component.rs draws the same box with opentui-rust and expects equal cells.

await renderComponent({
  fixture: "H.1/box",
  width: 24,
  height: 5,
  bare: () => (
    <box
      width={20}
      height={4}
      border
      borderStyle="rounded"
      borderColor="#5c9cf5"
      backgroundColor="#1e1e2e"
      title=" Hi "
      paddingLeft={1}
    >
      <text fg="#eeeeee">
        <b>Hello</b> 界
      </text>
    </box>
  ),
  ready: (frame) => frame.includes("Hello"),
})"#;

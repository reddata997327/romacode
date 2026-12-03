//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/OT/extmark-mouse.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { home, homeMasks, move, paste, press, release } from "./home"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The mouse ends inside an `[Image 1]` label. Both clients move the cursor to the label's nearer edge (a click, a
// drag) or to its end (a double-click, then Right), TS since #63989 (Core with #2064). On the press itself, Core moves
// the cursor already and Rust only at the release (parity/deviations/OT2064-extmark-mouse.md).


// A 1x1 PNG.
const png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg=="

export default definePty({
  args: [],
  cols: 100,
  rows: 30,
  ...home,
  setup: async (root) => {
    await Bun.write(`${root}/work/img.png`, Buffer.from(png, "base64"))
  },
  steps: [
    { until: { screen: "█▀▀█" }, settle: 500, timeout: 30_000 },
    { keys: "a ", settle: 300 },
    { keys: paste("img.png"), until: { screen: "[Image 1]" }, settle: 600 },
    { keys: "b", settle: 300, checkpoint: "label" },
    // Row 17, columns 19 to 27 hold the label.
    {
      keys: press(22, 17),
      settle: 200,
      checkpoint: "pressed",
      deviation: { file: "OT2064-extmark-mouse", lines: 1 },
    },
    { keys: release(22, 17), settle: 400, checkpoint: "clicked" },
    { keys: "X", settle: 400, checkpoint: "click-typed" },
    { keys: "\x7f", settle: 300 },
    { keys: press(16, 17), settle: 100 },
    { keys: move(19, 17) + move(22, 17), settle: 100 },
    { keys: release(22, 17), settle: 400, checkpoint: "dragged" },
    { keys: "\x1b[C", settle: 200 },
    { keys: press(25, 17) + release(25, 17), settle: 200 },
    { keys: press(25, 17) + release(25, 17), settle: 400, checkpoint: "double" },
    { keys: "\x1b[C", settle: 300 },
    { keys: "Y", settle: 400, checkpoint: "double-typed" },
  ],
  cursor: true,
  osc: [],
  masks: homeMasks,
})"#;

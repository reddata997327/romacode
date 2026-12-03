//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/M.3/menu-backgrounds.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { tokyonight } from "../M.2/system-theme.pty"
//   import { leave, opened, server } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The command menu's backgrounds under the `system` theme, in a terminal that reports Tokyo Night's colors: the
// panel's shade, the focused search field, the highlighted row and the half-block edge below the panel.



export default definePty({
  args: ["mini", "-s", "ses_mini"],
  cols: 80,
  rows: 30,
  palette: tokyonight,
  server: server(),
  setup: async (root) => {
    await Bun.write(
      `${root}/home/.config/romacode/cli.json`,
      JSON.stringify({ theme: { name: "system", mode: "system" }, mini: { splash: "hide" } }),
    )
  },
  steps: [
    { ...opened, until: { screen: "ctrl+p menu" } },
    { keys: "\x10", until: { screen: "Commands" }, settle: 400, checkpoint: "menu", backgrounds: "menu:backgrounds" },
    ...leave,
  ],
  exits: true,
})"#;

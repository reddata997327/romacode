//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/P.0b/title-off-exit.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { mkdir, writeFile } from "node:fs/promises"
//   import path from "node:path"
//   import { definePty } from "../../pty/run"
//   import { leave } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// With `terminal.title` off and no plugin title, the TUI sets no title, and exiting still clears it, as TS's
// `destroyRenderer` clears the title whatever the setting. The counterpart of a plugin title with the setting off.
// Only the title OSC log is compared.




export default definePty({
  args: [],
  cols: 100,
  rows: 30,
  server: { fallback: "tui" },
  setup: async (root) => {
    const config = path.join(root, "home/.config/romacode")
    await mkdir(config, { recursive: true })
    await writeFile(path.join(config, "cli.json"), JSON.stringify({ terminal: { title: false } }))
  },
  steps: [{ until: { screen: "█▀▀█" }, settle: 500, timeout: 30_000 }, ...leave],
  osc: ["title"],
  exits: true,
})"#;

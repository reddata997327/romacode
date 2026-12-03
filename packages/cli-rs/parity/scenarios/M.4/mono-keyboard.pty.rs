//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/M.4/mono-keyboard.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { config, leave, opened, server } from "../M.2/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `/settings` switches Mono on at runtime: mono turns the Kitty keyboard off (`onMonoChange`), as the keyboard
// sequences show. Core 0.9.4 queries the flags once more after it pushes them (parity/deviations/OT094-kitty-requery.md).


export default definePty({
  args: ["mini", "-s", "ses_mini"],
  cols: 70,
  rows: 30,
  server: server(),
  setup: (root) => config(root),
  steps: [
    opened,
    { keys: "/settings", settle: 300 },
    {
      keys: "\r",
      until: { screen: "Settings" },
      settle: 500,
      checkpoint: "settings",
      deviation: { file: "OT094-kitty-requery", lines: 2 },
    },
    ...Array.from({ length: 7 }, () => ({ keys: "\x1b[B", settle: 150 })),
    // TS's open panel animates its spinner preview once mono is on, so the screen does not settle.
    { keys: "\x1b[C", until: { screen: /Monochrome UI +on/ } },
    // Escape waits for the settings to close: with mono the Kitty keyboard is off, and a lone ESC not yet read would
    // join the next key.
    {
      keys: "\x1b",
      until: { gone: "Monochrome UI" },
      settle: 600,
      checkpoint: "mono",
      deviation: { file: "OT094-kitty-requery", lines: 2 },
    },
    ...leave,
  ],
  exits: true,
  keyboard: true,
  keyboardDeviation: { file: "OT094-kitty-requery", lines: 2 },
  masks: [{ pattern: /^[|┃]$/, reason: "the prompt keeps its border glyph until restart (deviation M06-mini-output)" }],
})"#;

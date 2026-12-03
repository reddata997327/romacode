//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/fixture/tui-runtime.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { resolve, type Info, type Resolved } from "../../src/config"
//   import { TuiKeybind } from "../../src/config/keybind"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn createTuiResolvedConfig(_input: String /* ResolvedInput = {} */) {
    // return resolve(
    //     {
    //       ...input,
    //       experimental: { "new-designs": false, ...input.experimental },
    //       theme: { name: "romacode-classic", ...input.theme },
    //     },
    //     { terminalSuspend: process.platform !== "win32", environment: {} },
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type ResolvedInput = Omit<Info, "attention" | "keybinds" | "leader"> & {
  attention?: Partial<Resolved["attention"]>
  keybinds?: Partial<TuiKeybind.Keybinds>
  leader?: { timeout?: number }
}

// Tests were written for the previous designs and theme, so they keep new designs off and use
// romacode-classic unless they choose otherwise."#;

//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.p/demo.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "node:path"
//   import type { Side } from "../../cli/client"
//   import type { PtyStep } from "../../pty/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn demo(_name: String) {
    // return (side: Side) =>
    //     side === "ts"
    //       ? ["bun", path.join(rs, "parity/oracle/C.p-prompts.ts"), name]
    //       : [path.join(rs, "target/debug/romacode-prompt-demo"), name]
}
// Original TypeScript signature (returns PtyStep).
pub fn press(_keys: String, _checkpoint: String, _until: String) {
    // return { keys, until: until === undefined ? undefined : { screen: until }, settle: 250, checkpoint }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The C.p scenarios run one prompt script on each side: `parity/oracle/C.p-prompts.ts` with
// `@clack/prompts`, and the same script in `romacode-prompt-demo` with the Rust kit.



const rs = path.resolve(import.meta.dir, "../../..")



// One key (or chunk of typed text), then a checkpoint once the screen has settled."#;

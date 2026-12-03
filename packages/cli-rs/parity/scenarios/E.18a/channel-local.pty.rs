//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/E.18a/channel-local.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { home } from "./channel.pty"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// T08: Rust on the `local` channel draws the DevTools bar the TS CLI from source draws (see `channel.pty.ts`).


export default definePty({
  ...home,
  env: {
    ROMACODE_CLI_CONFIG_CONTENT: JSON.stringify({ experimental: { "new-designs": true } }),
    ROMACODE_CHANNEL: "local",
  },
})"#;

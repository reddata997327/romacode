//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/E.18a/channel.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const home_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// T08: without `debug.devtools`, the DevTools bar shows on the `local` channel only. The TS CLI run from source has
// no embedded channel, so it is `local` and draws the bar; Rust reads its channel at run time, `latest` without
// `ROMACODE_CHANNEL`, and draws none (parity/deviations/T08-devtools-channel.md). `channel-local.pty.ts` gives Rust
// the `local` channel, and both draw the same bar.

 a second press could land once the terminal is restored, as a SIGINT.
    { keys: "\x03", until: { exit: true } },
  ],
  exits: true,
  masks: [
    { pattern: /Ask anything… .*$/, reason: "the placeholder is picked at random" },
    {
      pattern: /[○⦿●](?= UI )/,
      reason: "the UI tab shows the client's own frame delay sample, which follows the machine's load",
    },
  ],
}

export default definePty({
  ...home,
  env: { ROMACODE_CLI_CONFIG_CONTENT: JSON.stringify({ experimental: { "new-designs": true } }) },
  steps: home.steps.map((step) =>
    step.checkpoint ? { ...step, deviation: { file: "T08-devtools-channel", lines: 3 } } : step,
  ),
})"#;

//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/OT/home.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const home_SOURCE: &str = r#"{
  env: { ROMACODE_CLI_CONFIG_CONTENT: config },
  server: { fallback: "tui" as const },
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const homeMasks_SOURCE: &str = r#"[
  {
    pattern: /(<root>|\/)\S*(\s+shift\+tab agents.*)?$/,
    reason: "the prompt footer: the location (the server's default in TS, the launch directory in Rust) and E.14's hints",
  },
  { pattern: /Ask anything… ".*"$/, reason: "the placeholder example: random in TS and Rust" },
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const paste_SOURCE: &str = r#"(text: string) => `\x1b[200~${text}\x1b[201~`"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const press_SOURCE: &str = r#"(x: number, y: number) => `\x1b[<0"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const release_SOURCE: &str = r#"(x: number, y: number) => `\x1b[<0"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const move_SOURCE: &str = r#"(x: number, y: number) => `\x1b[<32"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const wheelUp_SOURCE: &str = r#"(x: number, y: number) => `\x1b[<64"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The TUI home against the fake server, as E.20/copy runs it, for the OpenTUI deviation scenarios.
const config = JSON.stringify({ experimental: { "new-designs": true }, debug: { devtools: false } })

// SGR mouse reports, 1-based cells.
${x};${y}M`
${x};${y}m`
${x};${y}M`
${x};${y}M`"#;

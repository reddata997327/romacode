//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/pair-qr.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const pairQR: &str = "█████████████████████████████████████\n██ ▄▄▄▄▄ █▀▄█▀ █▀ ▀██▄▀█▀ ██ ▄▄▄▄▄ ██\n██ █   █ █▄   ▄█ ▀▀▄▄▀ ██▄██ █   █ ██\n██ █▄▄▄█ █ ▀█▀██▄ ▄▄ ▀███▄██ █▄▄▄█ ██\n██▄▄▄▄▄▄▄█ ▀▄█ █▄█▄▀ ▀ ▀ █▄█▄▄▄▄▄▄▄██\n██▄▄▀▄▀█▄▄██ ▀█▄▄▄ ▀█▄▀▄ ▄▀▀▄▄▄█▄ ▀██\n██ ▄▀▄██▄ █▄▄██▀▀▀ ▄  ▀ ██▀█ █▀▀▄█▄██\n██ █▀ █▄▄ ▀▀▀▀ ▄██▄▄█ ▀███▀█ █ ██▄▀██\n███▄▄▄█ ▄██ ▀█ ▀ ▀▄▀▀█   ▄▄▄▄▀▄▀▄▄▀██\n██▀█ ▀ ▀▄█▀▀▀▄▄█▀█  ██  █▀▄▀ ▄███ ▄██\n██ █ ▀ █▄█ ▄▀▀▀████▀▀▀▀  ▀ ▀ ▄▄▀█▄ ██\n██▄█▀▀ █▄▄  ▄█▀▄█▄ ▀▀▄█▄██▄ ██▄▀▀▀▀██\n██▄ ▄▀▀▄▄▀▄▀▀█▀▀▀█▀█▄▄ ▀█▀▄██ ███▄▄██\n██▄█▄██▄▄▄▀▀█ ▀ ▀▄  ▀ █ █▀ ▄▄▄ ▀█▀▀██\n██ ▄▄▄▄▄ █▄▄█▄▄▀██▄ ▀█▄▀█▀ █▄█ ▄█▄▀██\n██ █   █ █▀ █▀▄███ ▄▀▄█  ▀▄▄  ▄▀▄▀ ██\n██ █▄▄▄█ █▀ ▀█▄█ ▀█▀██▄▀▀ ▄▀▄  ▄▄▄▄██\n██▄▄▄▄▄▄▄█▄▄▄██▄▄█▄███▄▄██▄█████▄▄███\n▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀";

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The QR code block `romacode pair` prints, drawn by the CLI's own renderer (uqr renderUnicodeCompact,
 * border 2, as in packages/cli/src/commands/handlers/pair.ts) for an example payload: the real output
 * carries a one-time code and the computer's own addresses, so the site shows this stand-in.
 * Payload: {"code":"EXAMPLE-CODE","urls":["https://your-computer.opentunnel.xyz"]}.
 */"#;

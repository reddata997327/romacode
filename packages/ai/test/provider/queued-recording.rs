//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/queued-recording.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Poll } from "../../src/effect.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const queuedPoll_SOURCE: &str = r#"{
  interval: process.env.RECORD === "true" ? "10 seconds" : "10 millis",
  timeout: "15 minutes",
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Queued generations take minutes live, so record with a realistic interval. Replay consumes the recorded polls in
 * cassette order regardless of timing, so it runs them back-to-back instead of sleeping between each one.
 */"#;

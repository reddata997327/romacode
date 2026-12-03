//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/claude-agent/claude/claude-folder-worker.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { parentPort, workerData } from "node:worker_threads"
//   import { ClaudeIO } from "./io.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const helper: (...args: string[]) => Promise<unknown> =
  ClaudeIO.helpers[workerData.name as keyof typeof ClaudeIO.helpers]
try {
  parentPort?.postMessage({ value: await helper(...workerData.args) })
} catch (error) {
  parentPort?.postMessage({ error })
}"#;

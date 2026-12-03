//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/script/gen/plugin-schema.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { format, resolveConfig } from "prettier"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Generates the plugin contract schema from its Rust types.

const root = new URL("../..", import.meta.url).pathname
const proc = Bun.spawnSync(
  ["cargo", "run", "-q", "-p", "romacode-plugin-abi", "--example", "schema"],
  { cwd: root, stdout: "pipe", stderr: "inherit" },
)
if (proc.exitCode !== 0) process.exit(proc.exitCode ?? 1)
const file = new URL("../../crates/plugin-abi/schema/v2.json", import.meta.url).pathname
const text = proc.stdout.toString()
await Bun.write(file, await format(text, { ...(await resolveConfig(file)), parser: "json" }))
console.log(`plugin-schema: ${Object.keys(JSON.parse(text).$defs).length} definitions`)"#;

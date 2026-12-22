// Regenerates `crates/plugin-abi/schema/v2.json` from the ABI itself: the
// `examples/schema.rs` binary of `romacode-plugin-abi` prints the contract's
// JSON Schema (draft 2020-12), and this writes it to the path the crate's
// docs quote (`schema/v2.json`).
//
// The run needs cargo; output is byte-stable for one revision of the crate.

import path from "node:path"
import process from "node:process"
import { existsSync, mkdirSync, writeFileSync } from "node:fs"
import { spawnSync } from "node:child_process"

const root = path.resolve(import.meta.dir, "..", "..")
const target = path.join(root, "crates", "plugin-abi", "schema", "v2.json")

const run = spawnSync(process.env.CARGO || "cargo", ["run", "--quiet", "-p", "romacode-plugin-abi", "--example", "schema"], {
  cwd: root,
  encoding: "utf8",
  maxBuffer: 64 * 1024 * 1024,
})
if (run.status !== 0) {
  console.error(`[plugin-schema] cargo run failed: ${run.stderr || run.stdout}`)
  process.exit(1)
}
const schema = run.stdout as string
if (!schema.startsWith("{")) {
  console.error("[plugin-schema] the example did not print a JSON document")
  process.exit(1)
}
JSON.parse(schema) // fail loudly on malformed output rather than commit it
mkdirSync(path.dirname(target), { recursive: true })
writeFileSync(target, schema.endsWith("\n") ? schema : schema + "\n")
console.log(`[plugin-schema] wrote ${path.relative(root, target)} (${schema.length} bytes)`)

// Regenerates what the repo derives and reports any committed artifact that is
// stale. What this covers (each is byte-stable for one revision of its source):
//
// * `crates/plugin-abi/schema/v2.json` — from `romacode-plugin-abi`'s
//   `examples/schema.rs`; the crate's docs quote this path.
// * `crates/plugin/src/script/romacode-plugin.d.ts` — checked against the
//   schema by `script/gen/plugin-types-ts.ts` (shape-level).
//
// Exit 0 = everything is fresh; exit 1 = drift (the findings print, and the
// schema regenerates only with `bun run generate`).

import path from "node:path"
import process from "node:process"
import { existsSync, readFileSync } from "node:fs"
import { spawnSync } from "node:child_process"

const root = path.resolve(import.meta.dir, "..")
let drifted = 0

// schema/v2.json: regenerate into a string and diff
const schemaPath = path.join(root, "crates", "plugin-abi", "schema", "v2.json")
const cargo = process.env.CARGO || "cargo"
const probe = spawnSync(cargo, ["--version"], { encoding: "utf8" })
if (probe.status !== 0) {
  console.error(
    `[drift] \`${cargo}\` is not usable (status ${probe.status}${probe.error ? `: ${probe.error.message}` : ""}): the Rust toolchain must be on PATH (or set CARGO); the schema comparison needs it to build \`romacode-plugin-abi\`'s schema example`,
  )
  process.exit(1)
}
const run = spawnSync(cargo, ["run", "--quiet", "-p", "romacode-plugin-abi", "--example", "schema"], {
  cwd: root,
  encoding: "utf8",
  maxBuffer: 64 * 1024 * 1024,
})
if (run.status !== 0) {
  console.error(`[drift] cargo run failed: ${run.stderr || run.stdout}`)
  process.exit(1)
}
const fresh = (run.stdout as string).replace(/\n$/, "") + "\n"
if (!existsSync(schemaPath)) {
  console.error(`[drift] ${path.relative(root, schemaPath)} is missing: run \`bun run generate\``)
  drifted += 1
} else if (readFileSync(schemaPath, "utf8") !== fresh) {
  console.error(`[drift] ${path.relative(root, schemaPath)} is stale: run \`bun run generate\``)
  drifted += 1
} else {
  console.log(`[drift] ${path.relative(root, schemaPath)} is fresh`)
}

// the d.ts against the schema
const check = spawnSync("bun", [path.join(root, "script", "gen", "plugin-types-ts.ts")], {
  cwd: root,
  encoding: "utf8",
  stdio: "inherit",
})
if (check.status !== 0) drifted += 1

process.exit(drifted > 0 ? 1 : 0)

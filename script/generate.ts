// `generate`: regenerates the artifacts the repo derives from its own sources.
// Both runs are byte-stable for one revision of the workspace, so the commits
// they produce are reviewable:
//
// * `crates/plugin-abi/schema/v2.json` — the plugin contract's JSON Schema,
//   from `romacode-plugin-abi`'s `examples/schema.rs`;
// * then the plugin d.ts is checked against the fresh schema (the d.ts's host
//   namespace mirrors the server API and is not regenerated here; the
//   contract's definitions are checked shape-by-shape).

import path from "node:path"
import process from "node:process"
import { spawnSync } from "node:child_process"

const root = path.resolve(import.meta.dir, "..")
let failed = 0

for (const script of ["gen/plugin-schema.ts", "gen/plugin-types-ts.ts"]) {
  const run = spawnSync("bun", [path.join(root, "script", script)], { cwd: root, stdio: "inherit" })
  if (run.status !== 0) failed += 1
}
process.exit(failed > 0 ? 1 : 0)

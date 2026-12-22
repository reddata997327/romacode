// `check:plugin-types`: the d.ts a script plugin types against, checked
// against the live contract schema. See `script/gen/plugin-types-ts.ts`.

import path from "node:path"
import process from "node:process"
import { spawnSync } from "node:child_process"

const root = path.resolve(import.meta.dir, "..")
const run = spawnSync("bun", [path.join(root, "script", "gen", "plugin-types-ts.ts")], {
  cwd: root,
  stdio: "inherit",
})
process.exit(run.status ?? 1)

// `perf`: builds the one server with release optimizations plus debug info,
// then runs it under `perf stat` when perf is available (a statistical
// profile needs `perf record`, which needs a TTY-free workload — the server's
// startup path is what this measures by default).
//
// Usage:
//   bun run perf                     # build + perf stat on the server binary
//   bun run perf -- <args...>        # run the server binary with extra args
//   bun run perf --bin romacode-cli  # profile a different workspace binary

import path from "node:path"
import process from "node:process"
import { existsSync, readFileSync, writeFileSync, mkdtempSync, rmSync } from "node:fs"
import { tmpdir } from "node:os"
import { spawnSync } from "node:child_process"

const root = path.resolve(import.meta.dir, "..")

const argv = process.argv.slice(2)
const binFlag = argv.indexOf("--bin")
const bin = binFlag >= 0 ? argv[binFlag + 1] : "romacode-server"
const rest = argv.filter((arg, index) => index !== binFlag && index !== binFlag + 1 && arg !== "--")

// A release profile with debug symbols exists so perf's output names frames;
// the workspace ships none, so this one is made for the run and cleaned up.
const cargoToml = path.join(root, "Cargo.toml")
const original = readFileSync(cargoToml, "utf8")
const perfProfile = `
# Added by \`bun run perf\` for the profiled run; removed on exit.
[profile.perf]
inherits = "release"
debug = true
`
if (!/^\[profile\.perf\]/m.test(original)) {
  writeFileSync(cargoToml, original + perfProfile)
}

function restore() {
  const current = readFileSync(cargoToml, "utf8")
  if (current !== original) writeFileSync(cargoToml, original)
}
process.on("exit", restore)
process.on("SIGINT", () => {
  restore()
  process.exit(130)
})

console.log(`[perf] building ${bin} in the perf profile (release + debuginfo)`)
const build = spawnSync("cargo", ["build", "--profile", "perf", "-p", `romacode-${bin === "romacode-server" ? "server" : bin.replace(/^romacode-/, "")}`], {
  cwd: root,
  stdio: "inherit",
})
if (build.status !== 0) process.exit(build.status ?? 1)

const binary = path.join(root, "target", "perf", bin)
if (!existsSync(binary)) {
  console.error(`[perf] no binary at ${binary}`)
  process.exit(1)
}

const hasPerf = spawnSync("perf", ["--version"], { encoding: "utf8" }).status === 0
if (!hasPerf) {
  console.log("[perf] perf is not installed: timing the run instead (install linux-perf for counters)")
  const started = performance.now()
  const run = spawnSync(binary, rest, { cwd: root, stdio: "inherit" })
  const seconds = (performance.now() - started) / 1000
  console.log(`[perf] ${bin} finished in ${seconds.toFixed(2)}s (code ${run.status})`)
  process.exit(run.status ?? 0)
}

const stat = spawnSync("perf", ["stat", "-d", binary, ...rest], { cwd: root, stdio: "inherit" })
process.exit(stat.status ?? 0)

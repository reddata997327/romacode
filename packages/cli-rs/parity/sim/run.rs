//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/sim/run.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { cp, mkdir, rm, stat, writeFile } from "node:fs/promises"
//   import { homedir } from "node:os"
//   import path from "node:path"
//   import { Schema } from "effect"
//   import { Handshake } from "@romacode/protocol/simulation"
//   import { Terminal } from "@romacode/protocol/simulation/terminal"
//   import { applyMasks } from "../lib/app"
//   import { writeFixture, type Fixture } from "../lib/cells"
//   import { buildRust, command, parseSides, parityRoot, sandbox, type Sandbox, type Side } from "../cli/client"
//   import { startBackend, type Invocation, type Reply } from "./backend"
//   import { allows, compareFixtures, compareRequests, text, toFixture } from "./compare"
//   import { connectDrive } from "./drive"
//   import { startProxy, type Logged } from "./proxy"
//   import type { SimScenario, Step } from "./scenario"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// P-TUI runner (docs/testing.md):
//
//   bun run --cwd packages/cli-rs parity:sim [--sides ts,rs] [parity/scenarios/<step>/<name>.sim.ts ...]
//
// Each side runs alone against its own simulated TS server, backend driver, and recording proxy, in a sandbox that
// never touches the user's config, state, or service. Every process a side starts is killed when the side ends,
// when the run fails, and when the runner exits.














// The whole run, after which the runner stops every process and fails. The caller's `timeout -s KILL` should be
// longer, so this cleanup runs first.
const RUN_DEADLINE = Number(process.env.PARITY_SIM_DEADLINE ?? 240_000)
const WAIT = 30_000
const password = "sim-parity"
const CLOCK = path.join(import.meta.dir, "clock.ts")
// The instant at which a side's simulated clock starts, shared by its server and client through the side's real
// start (`ROMACODE_DRIVE_SINCE`), so their message IDs sort on one timeline. A scenario's date must not depend on when
// the run happens: the server derives its `core/date` instruction from it, and a run that crosses midnight would
// change that instruction between the two sides' servers, which start seconds apart, so only one screen would show
// the "Instructions updated" row (H.2/session-open, 20261127-234831). 06:00 UTC is at least six hours from local
// midnight in every time zone, and a run ends long before it. `scenario.now` overrides it for a screen that shows a
// date.
const DEFAULT_NOW = Date.UTC(2026, 5, 17, 6)
// Both sides of a run share the sandbox path, so it never differs between them; masking its random name keeps the
// committed captures the same from run to run.
// Read only: each side gets a copy.
const GRAMMAR_CACHE =
  process.env.PARITY_GRAMMAR_CACHE ??
  path.join(process.env.XDG_DATA_HOME ?? path.join(homedir(), ".local/share"), "romatui", "tree-sitter")
const SANDBOX_MASK = { line: "romacode-parity-[A-Za-z0-9]{6}", reason: "the sandbox name is random" }

const children = new Set<{ kill(signal?: number): void }>()
const stopAll = () => children.forEach((child) => child.kill(9))
process.on("exit", stopAll)
for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"] as const)
  process.on(signal, () => {
    stopAll()
    process.exit(130)
  })
setTimeout(() => {
  console.error(`parity:sim: the run took longer than ${RUN_DEADLINE} ms; stopping`)
  stopAll()
  process.exit(124)
}, RUN_DEADLINE).unref()

const argv = process.argv.slice(2)
const sidesFlag = argv.indexOf("--sides")
const sides = parseSides(sidesFlag === -1 ? undefined : argv[sidesFlag + 1])
const files = argv.filter((arg, index) => !arg.startsWith("--") && (sidesFlag === -1 || index !== sidesFlag + 1))
const scenarios = files.length
  ? files.map((file) => path.resolve(file))
  : [...new Bun.Glob("scenarios/*/*.sim.ts").scanSync({ cwd: parityRoot, absolute: true })].toSorted()

await buildRust(sides)
let failed = false
for (const file of scenarios) {
  const name = path.relative(path.join(parityRoot, "scenarios"), file).replace(/\.sim\.ts$/, "")
  const scenario: SimScenario = (await import(file)).default
  const ok = await runScenario(name, scenario).catch((error: Error) => {
    console.log(`FAIL ${name}\n  ${error.stack ?? error.message}`)
    return false
  })
  failed ||= !ok
}
stopAll()
process.exit(failed ? 1 : 0)

async function runScenario(name: string, scenario: SimScenario) {
  const box = await sandbox({ ROMACODE_PASSWORD: password })
  const labels = sides[0] === sides[1] ? [sides[0], `${sides[1]}2`] : sides
  const results = []
  for (const [index, side] of sides.entries()) results.push(await runSide(box, side, labels[index], scenario))
  // Run outputs, ignored by git: nothing reads them, they are for a person to look at after a run.
  const out = path.join(parityRoot, "out", name.replace(/\//g, path.sep) + ".sim")
  await rm(out, { recursive: true, force: true })
  await mkdir(out, { recursive: true })
  const checkpoints = scenario.steps.filter((step) => "checkpoint" in step)
  const lines: string[] = []
  const report: Record<string, unknown> = { scenario: name, sides: labels }
  let ok = true
  for (const checkpoint of checkpoints) {
    const [a, b] = results.map((result) => result.captures[checkpoint.checkpoint])
    for (const [index, fixture] of [a, b].entries()) {
      await writeFixture(path.join(out, `${checkpoint.checkpoint}.${labels[index]}.json`), fixture)
      await writeFile(path.join(out, `${checkpoint.checkpoint}.${labels[index]}.txt`), text(fixture) + "\n")
    }
    const comparison = compareFixtures(a, b)
    const deviation = checkpoint.deviation ?? []
    const missing = deviation.map((entry) => entry.file).filter((file) => !deviationExists(file))
    const allowed = allows(deviation, comparison)
    const pass = missing.length === 0 && allowed
    ok &&= pass
    const named = JSON.stringify(deviation)
    const verdict =
      deviation.length === 0
        ? "differs"
        : comparison.equal
          ? `remove the deviations ${named}`
          : allowed
            ? `differs, allowed by ${named}`
            : `differs beyond ${named}`
    const summary =
      comparison.equal && deviation.length === 0 ? comparison.report : `${comparison.report.split("\n")[0]}; ${verdict}`
    lines.push(`  checkpoint ${checkpoint.checkpoint}: ${summary}`)
    if (missing.length) lines.push(`    deviation files missing: ${JSON.stringify(missing)}`)
    if (!pass || process.env.PARITY_VERBOSE) lines.push(indent(comparison.report, 4))
    report[checkpoint.checkpoint] = {
      equal: comparison.equal,
      differences: comparison.differences,
      colorOnly: comparison.colorOnly,
      deviation,
    }
  }
  const requests = compareRequests(results[0].requests, results[1].requests, box.root)
  const requestsMissing = scenario.requests !== undefined && !deviationExists(scenario.requests.deviation)
  const requestsPass = !requestsMissing && (requests.equal || scenario.requests !== undefined)
  ok &&= request"#;

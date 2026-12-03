//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/script/perf.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import os from "node:os"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Runs the performance scenarios (`crates/tui/tests/all/perf.rs`) and compares two runs.
//
//   bun run perf [--runs N] [--out FILE] [scenario...]   build the optimized test binaries, run every scenario (or the
//                                                         named ones) N times (default 5), each run in a process of
//                                                         its own, print a table and write the runs to FILE
//                                                         (default target/perf-runs/<commit>.json)
//   bun run perf --sites N [scenario...]                  sample the stack of every Nth allocation of the measured
//                                                         thread and print the top allocation sites per scenario
//   bun run perf compare BASE.json HEAD.json [--allocations PCT] [--instructions PCT] [--peak PCT]
//                                                         compare two such files; exits 1 on a regression
//
// Allocation counts and bytes are deterministic up to the timing of the fake server's answers, so they get a strict
// threshold: by default a regression is a median more than 0.1% above the base's, or the spread of the base's runs if
// that is larger. Instructions (the measured thread's, from a hardware counter) repeat within 0.1% for one binary but
// move by up to 3% between two builds of the same code, as the code's layout changes, so they get 3%; peaks get 1%,
// including the malloc peak of the scenarios that sample it (RomaTui's native memory with Rust's). Wall and CPU time,
// and the bytes still held at the end (`kept`, `malloc kept`), are printed for information only.

const root = new URL("..", import.meta.url).pathname
const args = process.argv.slice(2)

type Record = {
  scenario: string
  units: number
  allocations: number
  bytes: number
  peak: number
  kept: number
  all_allocations: number
  all_bytes: number
  all_peak: number
  /** Process-wide malloc, RomaTui's native memory included; only the scenarios that sample it have it. */
  malloc_peak?: number | null
  malloc_kept?: number | null
  instructions: number | null
  wall_ms: number
  cpu_ms: number | null
}

type Run = {
  commit: string
  branch: string
  date: string
  machine: { cpu: string; cores: number; kernel: string; load: number[] }
  runs: { [scenario: string]: Record[] }
}

const metrics = [
  ["allocations", "allocs", "exact"],
  ["bytes", "bytes", "bytes"],
  ["peak", "peak", "bytes"],
  ["all_allocations", "allocs (all)", "exact"],
  ["all_bytes", "bytes (all)", "bytes"],
  ["all_peak", "peak (all)", "bytes"],
  ["kept", "kept", "bytes"],
  ["malloc_peak", "malloc peak", "bytes"],
  ["malloc_kept", "malloc kept", "bytes"],
  ["instructions", "instructions", "count"],
  ["wall_ms", "wall ms", "ms"],
  ["cpu_ms", "cpu ms", "ms"],
] as const

type Metric = (typeof metrics)[number][0]

if (args[0] === "compare") await compare(args.slice(1))
else await measure(args)

async function measure(args: string[]) {
  const runs = Number(option(args, "--runs") ?? 5)
  const wanted = args.filter((arg, index) => !arg.startsWith("--") && !args[index - 1]?.startsWith("--"))
  // Each scenario's binary, by name.
  const binaries = new Map(
    build().flatMap((binary) =>
      run([binary, "--list", "--ignored", "perf::"])
        .split("\n")
        .filter((line) => line.endsWith(": test"))
        .map((line) => [line.slice("perf::".length, -": test".length), binary] as const),
    ),
  )
  const listed = [...binaries.keys()].sort()
  const scenarios = wanted.length ? listed.filter((name) => wanted.includes(name)) : listed
  if (!scenarios.length) throw new Error(`no scenario matches ${wanted.join(", ")}; there are ${listed.join(", ")}`)
  const commit = run(["git", "rev-parse", "--short=10", "HEAD"]).trim()
  const result: Run = {
    commit: commit + (run(["git", "status", "--porcelain", "--untracked-files=no"]).trim() ? "+dirty" : ""),
    branch: run(["git", "rev-parse", "--abbrev-ref", "HEAD"]).trim(),
    date: new Date().toISOString(),
    machine: {
      cpu: os.cpus()[0]?.model ?? "unknown",
      cores: os.cpus().length,
      kernel: os.release(),
      load: os.loadavg(),
    },
    runs: {},
  }
  const sites = option(args, "--sites")
  if (sites) {
    // Sampling slows the regions down and its own allocations are not counted, so its runs are not recorded.
    for (const scenario of scenarios) {
      const output = run(
        [binaries.get(scenario)!, `perf::${scenario}`, "--exact", "--ignored", "--nocapture", "--test-threads=1"],
        {
          TZ: "UTC",
          ROMACODE_PERF_SITES: sites,
        },
      )
      const lines = output.split("\n").filter((line) => line.startsWith("PERF-SITE "))
      console.log(`${scenario}:\n${lines.map((line) => `  ${line.slice("PERF-SITE ".length)}`).join("\n")}\n`)
    }
    return
  }
  // Rounds, not one scenario after another, so a burst of load spreads over all of them.
  for (let round = 0; round < runs; round++) {
    for (const scenario of scenarios) {
      const output = run(
        [binaries.get(scenario)!, `perf::${scenario}`, "--exact", "--ignored", "--nocapture", "--test-threads=1"],
        {
          TZ: "UTC",
        },
      )
      // The test harness prints the test's name on the same line, before it.
      const line = output.match(/PERF (\{.*\})$/m)
      if (!line) throw new Error(`perf::${scenario} printed no PERF line:\n${output}`)
      ;(result.runs[scenario] ??= []).push(JSON.parse(line[1]))
      process.stderr.write(`round ${round + 1}/${runs} ${scenario}\n`)
    }
  }
  result.machine.load = os.loadavg().map((load, index) => Math.max(load, result.machine.load[index]))
  const out = option(args, "--out") ?? `${root}target/perf-runs/${commit}.json`
  await Bun.write(out, JSON.stringify(result, null, 2) + "\n")
  console.log(table(result))
  console.log(`\nwritten to ${out}`)
}

async function compare(args: string[]) {
  const [basePath, headPath] = args.fil"#;

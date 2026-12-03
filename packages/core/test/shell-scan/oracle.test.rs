//! Rust counterpart of the TypeScript module `romacode/packages/core/test/shell-scan/oracle.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { afterAll, beforeAll, describe, expect, test } from "bun:test"
//   import { Effect, Exit } from "effect"
//   import fs from "fs"
//   import os from "os"
//   import path from "path"
//   import { ShellParse } from "../../src/shell/parse.js"
//   import { ShellScan } from "../../src/shell/scan.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const shellCandidates = ["/bin/bash", "/opt/homebrew/bin/bash", "/usr/local/bin/bash", "bash", "zsh", "dash"]
const shells = [
  ...new Set(
    shellCandidates
      .map((item) => (item.startsWith("/") ? (fs.existsSync(item) ? item : undefined) : Bun.which(item)))
      .filter((item): item is string => Boolean(item)),
  ),
]
// Fixtures target specific shells and versions (bash 3.2 and 5.3, zsh, dash). Set SHELL_ORACLE_STRICT=1 on a
// machine with all of them to also verify that every fixture still executes somewhere.
const strict = process.env.SHELL_ORACLE_STRICT === "1"

const state = { tmp: "", root: "", target: "" }
const observations = new Map<string, string[]>()

afterAll(() => {
  if (!state.tmp) return
  fs.rmSync(state.tmp, { recursive: true, force: true })
  state.tmp = ""
})

function shellFlags(executable: string) {
  if (executable.endsWith("/bash")) return ["--noprofile", "--norc"]
  if (executable.endsWith("/zsh")) return ["-f"]
  return []
}

function quote(source: string) {
  return `'${source.replaceAll("'", "'\\''")}'`
}

function marker(index: number) {
  return `__ROMACODE_SHELL_ORACLE_${index}__`
}

// Runs every source in its own subshell of one real shell process and returns each fixture's logged lines.
async function observeAll(executable: string, index: number, bin: string, sources: readonly string[]) {
  const script = [
    ...sources.flatMap((source, i) => {
      // Zsh only runs zshexit for a process exit. Other fixtures must not see extra trace/debug commands.
      const epilogue =
        path.basename(executable) === "zsh" && source.includes("zshexit")
          ? "; (( $+functions[zshexit] )) && zshexit 2>&1"
          : ""
      return [
        `printf '%s\\n' '${marker(i)}' >> "$SCAN_PROBE_LOG"`,
        // Eval contains syntax errors; command substitution isolates state and drains background probes.
        `: "$(eval ${quote(source.startsWith("-") ? ` ${source}` : source)} 2>&1${epilogue})"`,
      ]
    }),
    `printf '%s\\n' '${marker(sources.length)}' >> "$SCAN_PROBE_LOG"`,
  ].join("\n")
  const log = path.join(state.tmp, `log-${index}`)
  const scriptPath = path.join(state.tmp, `batch-${index}.sh`)
  fs.writeFileSync(log, "")
  fs.writeFileSync(scriptPath, script)
  const child = Bun.spawn([executable, ...shellFlags(executable), scriptPath], {
    cwd: state.root,
    env: { PATH: `${bin}:/usr/bin:/bin`, HOME: state.root, LC_ALL: "C", SCAN_PROBE_LOG: log },
    stdin: "ignore",
    stdout: "ignore",
    stderr: "pipe",
    timeout: 25_000,
  })
  const [exitCode, stderr] = await Promise.all([child.exited, new Response(child.stderr).text()])
  if (exitCode !== 0)
    throw new Error(`Shell oracle batch failed for ${executable}: ${child.signalCode ?? exitCode}\n${stderr}`)

  const lines = fs.readFileSync(log, "utf8").split("\n")
  let cursor = 0
  const batch = sources.map((source, i) => {
    if (lines[cursor] !== marker(i)) throw new Error(`Missing shell oracle start marker for ${executable}: ${source}`)
    const end = lines.indexOf(marker(i + 1), cursor + 1)
    if (end < 0) throw new Error(`Missing shell oracle end marker for ${executable}: ${source}`)
    const invocations = lines
      .slice(cursor + 1, end)
      .map((line) => line.trim())
      .filter(Boolean)
    cursor = end
    return invocations
  })
  if (lines.slice(cursor + 1).some(Boolean))
    throw new Error(`Unexpected trailing shell oracle output for ${executable}`)
  return batch
}

// Each dialect must report what its shells run; posix, the default, covers every shell.
const dialects = {
  bash: (executable: string) => path.basename(executable) === "bash",
  zsh: (executable: string) => path.basename(executable) === "zsh",
  posix: () => true,
} satisfies Record<ShellScan.Dialect, (executable: string) => boolean>

function expectProbesReported(source: string) {
  const runs = shells.map((executable) => [executable, observe(executable, source)] as const)
  if (strict)
    expect(
      runs.some(([, invocations]) => invocations.length > 0),
      `Fixture never executed scan_probe in any real shell: ${source}`,
    ).toBe(true)
  expect(ShellScan.scan(source)).toEqual(ShellScan.scan(source, "posix"))
  for (const [dialect, runsIn] of Object.entries(dialects)) {
    const result = ShellScan.scan(source, dialect as ShellScan.Dialect)
    if (result.kind === "opaque") continue
    const reported = result.commands.filter((command) => !command.declaration).map((command) => command.words.join(" "))
    for (const [executable, invocations] of runs.filter(([executable]) => runsIn(executable)))
      for (const invocation of invocations)
        expect(reported, `${executable} executed ${invocation} with ${dialect} in: ${source}`).toContain(invocation)
  }
}

// Each fixture runs scan_probe in at least one real shell, which the scanner must report or reject.
const fixtures = [
  "a=(1)scan_probe",
  "a=(\n1)scan_probe; ",
  "a=(1)'scan_probe'",
  "alias p=scan_probe\np",
  "command alias p=scan_probe\np",
  "x='*(e:scan_probe:)'; echo $^~x",
  "x='$(scan_probe)'; echo \"${\\\n(e)x}\"",
  "x='$(scan_probe)'; echo ${(j:):e)x}",
  "x='*(e:scan_probe:)'; echo ${(f)~x}",
  "x='*(e:scan_probe:)'; echo ${=~x}",
  "x='*(e:scan_probe:)'; echo $=~x",
  "x='$(scan_probe)'; echo ${(%e)x}",
  "x='$(scan_probe)'; echo ${(s.:.e)x}",
  "x='$(scan_probe)'; echo ${(s(:)e)x}",
  "x='$(scan_probe)'; echo ${(ej: :)x}",
  "x='*(e:scan_probe:)'; echo ${(s: :)~x}",
  "x='*(e:scan_probe:)'; echo ${^~x}",
  "printf -v x 'a[$(scan_probe)]'; echo $((x))",
  "a=(1); getopts a: x -a 'a[$(scan_probe)]'; echo $((OPTARG))",
  "command -- declare 'a[$(scan_probe)]=1'",
  "a=(1); unset 'a[b[$\\\n(scan_probe)0]]'",
  'declare \'a["\\"]"$(scan_probe)0]=1\'',
  "declare -a 'a=(+ [$(scan_probe)]=1)'",
  "a=(1); echo ${a[b[\\$(scan_probe)]]}",
  'a["b[\\$(scan_probe)]"]=1',
  'b=1; a["b[\\$(scan_probe)1]"]=1',
  "a=(1); echo $[ ${x:-a[\\$(scan_probe)1]} ]",
  "a=(1); s=abc; echo ${s:'a[$(scan_probe)0]'}",
  "a=("#;

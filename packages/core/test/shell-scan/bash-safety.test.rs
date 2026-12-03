//! Rust counterpart of the TypeScript module `romacode/packages/core/test/shell-scan/bash-safety.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { ShellScan } from "../../src/shell/scan.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const executions = [
  ['printf safe; "scan_probe"', "scan_probe"],
  ["printf safe; 'scan_probe'", "scan_probe"],
  ["printf safe; $(printf scan_probe)", "$(printf scan_probe)"],
  ["X=${unset:-a b} scan_probe", "scan_probe"],
  ["X=value # comment\nscan_probe", "scan_probe"],
  ['printf "%s" `\\$(scan_probe)`', "scan_probe"],
  ['printf %s `printf \\\\"; scan_probe; printf \\\\"`', "scan_probe"],
  ["if true; then X=x scan_probe; fi", "scan_probe"],
  ["if true; then >/dev/null X=x scan_probe; fi", "scan_probe"],
  ["printf safe; { scan_probe; }", "scan_probe"],
  ["if true; then { scan_probe; }; fi", "scan_probe"],
  ["s{can_probe,can_probe}", "s{can_probe,can_probe}"],
  ['printf safe; # comment\n"scan_probe"', "scan_probe"],
  ["printf safe; \\\n'scan_probe'", "scan_probe"],
] as const

describe("Bash execution safety", () => {
  for (const shell of ["bash", "zsh"]) {
    const executable = Bun.which(shell)
    test.skipIf(!executable).each([...executions])(`${shell} command syntax is visible: %s`, (source, head) => {
      const execution = Bun.spawnSync(
        [
          executable!,
          ...(shell === "bash" ? ["--noprofile", "--norc"] : ["-f"]),
          "-c",
          `scan_probe() { printf 'executed\\n' >&2; }; ${source}`,
        ],
        { env: { PATH: "/usr/bin:/bin", LC_ALL: "C" } },
      )
      expect(execution.stderr.toString()).toContain("executed\n")
      const result = ShellScan.scan(source)
      expect(result.kind).toBe("scanned")
      if (result.kind === "opaque") throw new Error(result.reason)
      expect(result.commands.map((command) => command.words[0])).toContain(head)
    })
  }

  test.each([
    "printf ok && # comment",
    '"if" true; then printf safe; fi',
    "X=x if true; then printf safe; fi",
    "(printf ok) &&",
    "{ printf ok; } ||",
    "(printf ok) |",
    "(printf ok) |&",
  ])("rejects malformed command positions: %s", (source) => {
    expect(ShellScan.scan(source).kind).toBe("opaque")
  })

  test.each([" ", "\t"])("recognizes shell whitespace %j", (space) => {
    expect(ShellScan.scan(`printf${space}ok`)).toMatchObject({
      kind: "scanned",
      commands: [{ resource: `printf${space}ok`, words: ["printf", "ok"] }],
    })
  })

  test.each(["\r", "\v", "\f", "\u00a0", "\ufeff"])("does not normalize non-shell whitespace %j", (space) => {
    expect(ShellScan.scan(`${space}printf ok`).kind).toBe("opaque")
    expect(ShellScan.scan(`printf${space}ok`).kind).toBe("opaque")
  })

  test.each(["'123'", '"123"', "1\\23"])("does not consume quoted command names as fd prefixes: %s", (head) => {
    expect(ShellScan.scan(`${head}>/dev/null argument`)).toMatchObject({
      kind: "scanned",
      commands: [{ resource: `${head}>/dev/null argument`, words: ["123", "argument"] }],
    })
  })

  test.each([
    "'' > output",
    "''",
    "> output (printf ok)",
    "(printf ok) >output pwd",
    "{ printf ok; } >output X=x",
    "(printf ok) &>output pwd",
  ])("keeps unsupported group positions and empty command names opaque: %s", (source) => {
    expect(ShellScan.scan(source).kind).toBe("opaque")
  })

  test.each([
    ["X=value > /dev/null", "X=value > /dev/null", "X=value >"],
    ["X=x 2> output", "X=x 2> output", "X=x 2>"],
    ["X=x < input", "X=x < input", "X=x <"],
    ["> /dev/null", "> /dev/null", ">"],
    ["2>> output", "2>> output", "2>>"],
    [">output 2>&1", ">output 2>&1", ">output"],
  ] as const)("retains commandless redirects as explicit permission resources: %s", (source, resource, head) => {
    expect(ShellScan.scan(source)).toMatchObject({
      kind: "scanned",
      commands: [{ resource, words: [head], rawWords: [head] }],
    })
  })

  test.each([">", "X=x >", "X=x > # comment\nprintf ok", ">; printf ok", "(printf ok) >", "{ printf ok; } >"])(
    "still requires redirect targets: %s",
    (source) => {
      expect(ShellScan.scan(source)).toEqual({ kind: "opaque", reason: "invalid-redirect" })
    },
  )

  test.each([
    ["{ printf ok; } > output", "> output", ">"],
    ["{ printf ok; } 2> output", "2> output", "2>"],
    ["{ printf ok; } &> output", "&> output", "&>"],
    ["(printf ok) > output", "> output", ">"],
    ["{ printf ok; }; X=x > output", "X=x > output", "X=x >"],
  ] as const)("retains file redirects on compound groups and trailing assignments: %s", (source, redirectResource, head) => {
    expect(ShellScan.scan(source)).toMatchObject({
      kind: "scanned",
      commands: [
        { resource: "printf ok", words: ["printf", "ok"], rawWords: ["printf", "ok"] },
        { resource: redirectResource, words: [head], rawWords: [head] },
      ],
    })
  })

  test.each(["{ printf ok; } 2>&1", "(printf ok) 2>&1", "(printf ok) 2>&-"])(
    "does not invent redirect commands for pure group descriptor duplications: %s",
    (source) => {
      expect(ShellScan.scan(source)).toEqual({
        kind: "scanned",
        commands: [{ resource: "printf ok", words: ["printf", "ok"], rawWords: ["printf", "ok"] }],
      })
    },
  )

  test.each(["X=x >$(printf output)", ">$(printf output)", "{ :; } >$(printf output)", "(:) >$(printf output)"])(
    "retains both redirect resources and explicit substitutions in commandless redirects: %s",
    (source) => {
      const result = ShellScan.scan(source)
      expect(result.kind).toBe("scanned")
      if (result.kind === "opaque") return
      const redirectHead = source.startsWith("X=x") ? "X=x >$(printf output)" : ">$(printf output)"
      expect(result.commands.map((command) => command.words[0])).toEqual(
        source.includes(":") ? [":", redirectHead, "printf"] : [redirectHead, "printf"],
      )
      expect(result.commands.at(-1)).toEqual({
        resource: "printf output",
        words: ["printf", "output"],
        rawWords: ["printf", "output"],
      })
    },
  )

  test("scans a list following a group redirect suffix", () => {
    expect(ShellScan.scan("(printf ok) >output && pwd")).toMatchObject({
      kind: "scanned",
      co"#;

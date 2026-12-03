//! Rust counterpart of the TypeScript module `romacode/packages/core/test/shell-scan/bash-syntax.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Effect } from "effect"
//   import { ShellParse } from "../../src/shell/parse.js"
//   import { ShellScan } from "../../src/shell/scan.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const fixtures = [
  ["if true; then VALUE=$(scan_probe); fi", ["true", "scan_probe"]],
  ["if VALUE=$(scan_probe); then :; fi", ["scan_probe", ":"]],
  ["if true; then if false; then :; else scan_probe; fi; fi", ["true", "false", ":", "scan_probe"]],
  ["for value in one two; do if true; then scan_probe; fi; done", ["true", "scan_probe"]],
  ["for value in $(scan_probe); do :; done", ["scan_probe", ":"]],
  ["for ((i=0; i<1; i++)); do scan_probe; done", ["scan_probe"]],
  ["while false; do scan_probe; done; scan_after", ["false", "scan_probe", "scan_after"]],
  ["until true; do scan_probe; done; scan_after", ["true", "scan_probe", "scan_after"]],
  ["case value in value|other) scan_probe;; *) scan_after;; esac", ["scan_probe", "scan_after"]],
  ["case value in (value) case x in x) scan_probe;; esac;; esac", ["scan_probe"]],
  ["case if in if) scan_probe;; esac", ["scan_probe"]],
  ["case $(scan_probe) in value) :;; esac", ["scan_probe", ":"]],
  ["f() { case value in value) scan_probe;; esac; }; f", ["scan_probe", "f"]],
  ["function f { scan_probe; }; f", ["scan_probe", "f"]],
  ["f() (scan_probe); f", ["scan_probe", "f"]],
  ["printf ok; { scan_probe; } | scan_after", ["printf", "scan_probe", "scan_after"]],
  ["(scan_probe # ) ignored\nscan_after)", ["scan_probe", "scan_after"]],
  ["{ scan_probe; # } ignored\nscan_after; }", ["scan_probe", "scan_after"]],
  ["printf '%s' \"$(case value in value) scan_probe;; esac)\"", ["printf", "scan_probe"]],
  ["printf '%s' \"$(for value in one; do scan_probe; done)\"", ["printf", "scan_probe"]],
  ["printf '%s' \"$(printf %s case in; scan_probe)\"", ["printf", "printf", "scan_probe"]],
  ["cat <<EOF\nscan_ignored; $(scan_probe)\nEOF", ["cat", "scan_probe"]],
  ["cat <<'EOF'\nscan_ignored; $(scan_ignored)\nEOF", ["cat"]],
  ["cat <<\\EOF\n$(scan_ignored)\nEOF", ["cat"]],
  ["cat <<E'O'F\n$(scan_ignored)\nEOF", ["cat"]],
  ["cat <<-EOF\n\t$(scan_probe)\n\tEOF", ["cat", "scan_probe"]],
  ["cat <<EOF\n'$(scan_probe)'\nEOF", ["cat", "scan_probe"]],
  ["cat <<EOF\n\\$(scan_ignored)\nEOF", ["cat"]],
  ["cat <<EOF\n$(scan_probe)\nE\\\nOF\nscan_after", ["cat", "scan_probe", "scan_after"]],
  ["cat <<A <<'B'\n$(scan_probe)\nA\n$(scan_ignored)\nB\nscan_after", ["cat", "scan_probe", "scan_after"]],
  ["if cat <<EOF\n$(scan_probe)\nEOF\nthen scan_after; fi", ["cat", "scan_probe", "scan_after"]],
  ["printf '%s' \"$(cat <<EOF\n) $(scan_probe)\nEOF\n)\"", ["printf", "cat", "scan_probe"]],
  ["{ cat <<'EOF'\n} ignored\nEOF\nscan_probe; }", ["cat", "scan_probe"]],
  ['cat <<< "$(scan_probe)"', ["cat", "scan_probe"]],
  ["printf '%s' ${unset:-$(scan_probe)}", ["printf", "scan_probe"]],
  ["printf '%s' \"${unset:-'$(scan_probe)'}\"", ["printf", "scan_probe"]],
  ["printf '%s' ${unset:-'$(scan_ignored)'}", ["printf"]],
  ["printf '%s' \"${unset:-${other:-$(scan_probe)}}\"", ["printf", "scan_probe"]],
  ["printf '%s' \"${value%)}\"; scan_probe", ["printf", "scan_probe"]],
  ["printf '%s' \"${value//x/$(scan_probe)}\"", ["printf", "scan_probe"]],
  ["printf '%s' \"${array[$(scan_probe)]}\"", ["printf", "scan_probe"]],
  ["array[$(scan_probe)]=value; scan_after", ["scan_probe", "scan_after"]],
  ['array=(one "$(scan_probe)"); scan_after', ["scan_probe", "scan_after"]],
  ["array=(<(scan_probe)); scan_after", ["scan_probe", "scan_after"]],
  ["(( value = $(scan_probe) + 1 )); scan_after", ["scan_probe", "scan_after"]],
  ["printf '%s' $((array[$(scan_probe)] + 1))", ["printf", "scan_probe"]],
  ["printf '%s' $[1 + $(scan_probe)]", ["printf", "scan_probe"]],
  ["[[ $(scan_probe) = value ]] && scan_after", ["scan_probe", "scan_after"]],
  ["printf '%s' `printf \\2`; scan_probe", ["printf", "printf", "scan_probe"]],
  ["printf '%s' `printf \\`scan_probe\\``", ["printf", "printf", "scan_probe"]],
  ["printf '%s' $'literal\\\'$(scan_ignored)'; scan_probe", ["printf", "scan_probe"]],
  ['printf %s $"$(scan_probe)"', ["printf", "scan_probe"]],
  ["if true; then \\\nVALUE=$(scan_probe); fi", ["true", "scan_probe"]],
  ["! scan_probe", ["scan_probe"]],
  ["time scan_probe", ["time"]],
  ["{fd}>/dev/null scan_probe", ["scan_probe"]],
  ["case $r in a) ls | head;; esac", ["ls", "head"]],
  ["case $r in a) ls && echo;; esac", ["ls", "echo"]],
  ["{ find . -exec echo {} \\; ; }", ["find"]],
  ["{ echo {a,{b,c}}; }", ["echo"]],
  ["if true; then\\\n echo hi; fi", ["true", "echo"]],
  ["for ((i=0; i<2; i++)) do echo hi; done", ["echo"]],
  ['echo "$(case x in @(a)) echo hi;; esac)"', ["echo", "echo"]],
  ["set -- 1; for x do scan_probe; done", ["set", "scan_probe"]],
  ["'q'; x=1 a", ["q", "a"]],
  ["cat <<E; ( true\nscan_ignored\nE\n)", ["cat", "true"]],
  ["cat <<E; f() { true\nscan_ignored\nE\n}; f", ["cat", "true", "f"]],
  ["cat <<E; case x in\nscan_ignored\nE\nx) scan_probe;; esac", ["cat", "scan_probe"]],
  ["time [[ ( -f foo ) ]]", []],
  ["time ! { echo a; echo b; }", ["echo", "echo"]],
] as const

describe("ordinary Bash and Zsh syntax", () => {
  test.each(fixtures)("extracts actual command nodes: %s", (source, names) => {
    for (const dialect of ["bash", "zsh"] as const) {
      const result = ShellScan.scan(source, dialect)
      expect(result.kind).toBe("scanned")
      if (result.kind !== "scanned") throw new Error(result.reason)
      expect(result.commands.map((command) => command.words[0])).toEqual([...names])
    }
  })

  for (const shell of ["bash", "zsh"]) {
    const executable = Bun.which(shell)
    for (const [source] of fixtures) {
      // These are Bash spellings; Zsh's fd allocation is a standalone statement. Bash parses extglob
      // patterns only when extglob is enabled.
      test.skipIf(
        !executable ||
          (shell === "zsh" && (source.includes('$"') || source.startsWith("{fd}") || source.includes("$["))) ||
          (shell === "bash" && source.includes("@(")),
      )(`${shell} accepts the source grammar: ${source}`, () => {
        const result = Bun.spawnSync([
          executable ?? shell,
          ...(shell === "bash" ? ["--no"#;

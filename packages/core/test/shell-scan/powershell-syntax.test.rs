//! Rust counterpart of the TypeScript module `romacode/packages/core/test/shell-scan/powershell-syntax.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { ShellScan } from "../../src/shell/scan.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("PowerShell practical syntax", () => {
  test.each([
    ["$result = git status", ["git status"]],
    ["$result += (git status)", ["git status"]],
    ["[string]$result = git status", ["git status"]],
    ["$x = 1; $x++; git status", ["git status"]],
    ["$true; 1 + 2; 'literal'; git status", ["git status"]],
    ["${result}# ignored\ngit status", ["git status"]],
    [
      "Write-Output { ${result}# ignored\ngit status }",
      ["Write-Output { ${result}# ignored\ngit status }", "git status"],
    ],
    ["Switch-Branch main; Function-Name arg", ["Switch-Branch main", "Function-Name arg"]],
    ["(git status)", ["git status"]],
    ["@(git status; git diff)", ["git status", "git diff"]],
    ["$x = @{ status = git status; count = 1 }", ["git status"]],
    ["if (Test-Path file) { git status } else { git diff }", ["Test-Path file", "git status", "git diff"]],
    ["if ($true) { git status } elseif ($false) { git diff }", ["git status", "git diff"]],
    ["foreach ($file in (Get-ChildItem .)) { Get-Content $file }", ["Get-ChildItem .", "Get-Content $file"]],
    ["foreach ($file in Get-ChildItem .) { Get-Content $file }", ["Get-ChildItem .", "Get-Content $file"]],
    ["for ($i = 0; $i -lt 2; $i++) { git status }", ["git status"]],
    ["while (Test-Path file) { git status; break }", ["Test-Path file", "git status"]],
    ["do { git status } until ($true)", ["git status"]],
    ["function Get-Status { param($file); git status }; Get-Status", ["git status", "Get-Status"]],
    ["function Get-Status($file = (Get-Item .)) { git status }", ["Get-Item .", "git status"]],
    [
      "try { git status } catch { Write-Output $_ } finally { git diff }",
      ["git status", "Write-Output $_", "git diff"],
    ],
    ["& { git status }", ["& { git status }", "git status"]],
    ["return git status", ["git status"]],
    ["<# <# ignored } #> #> ignored\ngit status", ["git status"]],
    ["git <# ignored #> status", ["git <# ignored #> status"]],
    ['Write-Output "$(git status)"', ['Write-Output "$(git status)"', "git status"]],
    [
      'Write-Output "$(Write-Output "$(git status)")"',
      ['Write-Output "$(Write-Output "$(git status)")"', 'Write-Output "$(git status)"', "git status"],
    ],
    ["Write-Output @'\n$(not-a-command)\n'@; git status", ["Write-Output @'\n$(not-a-command)\n'@", "git status"]],
    ['Write-Output @"\n$(git status)\n"@', ['Write-Output @"\n$(git status)\n"@', "git status"]],
    [
      "cmd.exe --% $(literal) > literal.txt; still-literal\ngit status",
      ["cmd.exe --% $(literal) > literal.txt; still-literal", "git status"],
    ],
    [
      'cmd.exe --% "literal|still-literal" | Write-Output done',
      ['cmd.exe --% "literal|still-literal"', "Write-Output done"],
    ],
    ["Write-Output '--%' ; git status", ["Write-Output '--%'", "git status"]],
    ["Write-Output prefix--% literal; git status", ["Write-Output prefix--% literal", "git status"]],
    ["git status |\n\n# comment\nOut-String", ["git status", "Out-String"]],
    ["ssh user@'host'", ["ssh user@'host'"]],
    ["git clone git@'github.com':org/repo", ["git clone git@'github.com':org/repo"]],
    ["switch ($x) { default { git status } }", ["git status"]],
    ["switch ('a#b') { a#b { git status } }", ["git status"]],
    ["[Parameter(Mandatory=$true)] param([string]$x = (git status)) git diff", ["git status", "git diff"]],
    ['@"\n$(Write-Output \'\n"@\'; git status)\n"@', ["Write-Output '\n\"@'", "git status"]],
    ["class C { [int]$x = (git status); [void] M() { git diff } }", ["git status", "git diff"]],
    ["enum Color { Red; Green = 2 }; git status", ["git status"]],
    ["[IO.File]::Delete('C:\\victim')", ["[IO.File]::Delete('C:\\victim')"]],
    [
      '[scriptblock]::Create("Remove-Item victim").Invoke()',
      ['[scriptblock]::Create("Remove-Item victim")', '[scriptblock]::Create("Remove-Item victim").Invoke()'],
    ],
    [
      '([scriptblock]::Create("Remove-Item victim")).Invoke()',
      ['[scriptblock]::Create("Remove-Item victim")', '([scriptblock]::Create("Remove-Item victim")).Invoke()'],
    ],
    [
      '$ExecutionContext.InvokeCommand.InvokeScript("Remove-Item victim")',
      ['$ExecutionContext.InvokeCommand.InvokeScript("Remove-Item victim")'],
    ],
    ["Write-Output $proc.Kill()", ["Write-Output $proc.Kill()", "$proc.Kill()"]],
    ["$proc.'Kill'(); $proc.('Ki' + 'll')(); $proc?.Dispose()", ["$proc.'Kill'()", "$proc.('Ki' + 'll')()", "$proc?.Dispose()"]],
    [
      "[IO.File]::De`lete('x'); [IO.File]:: Delete('y'); $proc.\nKill()",
      ["[IO.File]::De`lete('x')", "[IO.File]:: Delete('y')", "$proc.\nKill()"],
    ],
    ['"payload" >> ~/.bashrc; (git status) > out.txt', ['"payload" >> ~/.bashrc', "(git status) > out.txt", "git status"]],
  ] as const)("extracts command resources from %s", (source, resources) => {
    const result = ShellScan.scanPowerShell(source)
    expect(result.kind).toBe("scanned")
    if (result.kind === "opaque") return
    expect(result.commands.map((command) => command.resource)).toEqual([...resources])
  })

  test.each(["\n", "\r", "\r\n"])(
    "distinguishes standalone continuations from escapes inside tokens: %j",
    (newline) => {
      expect(ShellScan.scanPowerShell(`git \`${newline}\tstatus`)).toMatchObject({
        kind: "scanned",
        commands: [{ words: ["git", "status"], rawWords: ["git", "status"] }],
      })
      expect(ShellScan.scanPowerShell(`Write-Output left\`${newline}right`)).toMatchObject({
        kind: "scanned",
        commands:
          newline === "\r\n"
            ? [
                { words: ["Write-Output", "left\r"], rawWords: ["Write-Output", "left`\r"] },
                { words: ["right"], rawWords: ["right"] },
              ]
            : [{ words: ["Write-Output", `left${newline}right`], rawWords: ["Write-Output", `left\`${newline}right`] }],
      })
    },
  )

  test("decodes literal backtick escapes without evaluating expressions", () => {
    const source = '& "W"#;

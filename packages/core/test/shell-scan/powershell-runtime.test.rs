//! Rust counterpart of the TypeScript module `romacode/packages/core/test/shell-scan/powershell-runtime.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { ShellScan } from "../../src/shell/scan.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const pwsh = process.env.SHELL_SCAN_PWSH ?? Bun.which("pwsh")

// These ordinary forms must stay accepted, not disappear behind the oracle's opaque-result filter.
const supported = [
  "Invoke-ProbeA; Invoke-ProbeB",
  "$result = Invoke-ProbeA; Invoke-ProbeB",
  "if (Invoke-ProbeA) { Invoke-ProbeB } else { Invoke-ProbeC }",
  "foreach ($item in (Invoke-ProbeA)) { Invoke-ProbeB }",
  "function Get-Probe { param($x); Invoke-ProbeB }; Invoke-ProbeA",
  "$x = @{ first = Invoke-ProbeA; second = @(Invoke-ProbeB; Invoke-ProbeC) }",
  'Invoke-ProbeA "$(Invoke-ProbeB "$(Invoke-ProbeC)")"',
  "Invoke-ProbeA | ForEach-Object { Invoke-ProbeB }",
  "Invoke-ProbeA @'\nliteral ; }\n'@; Invoke-ProbeB",
  'Invoke-ProbeA @"\n$(Invoke-ProbeB)\n"@; Invoke-ProbeC',
  "Invoke-ProbeA `\n  argument; Invoke-ProbeB",
  "Invoke-ProbeA 2>&1; Invoke-ProbeB",
  "& 'Invoke-ProbeA' argument; Invoke-ProbeB",
  "Invoke-ProbeA --% literal; ignored\nInvoke-ProbeB",
  "$x = $(switch (${probe}#)\n) { default { Invoke-ProbeA; Invoke-ProbeB } })",
  "${probe}<# comment #>; Invoke-ProbeA",
  "Invoke-ProbeA user@'host'; Invoke-ProbeB",
  '"$("a""; Invoke-ProbeA; "b"")"',
  'Invoke-ProbeA "$(Invoke-ProbeB "a"")"',
  '@"\n$(Invoke-ProbeA \'\n"@\')\n"@',
  '@"\n$(Invoke-ProbeA @\'\n"@\n\'@)\n"@',
  "@'\u00a0\n'@; Invoke-ProbeA",
  "$probe[-$(Invoke-ProbeA)]",
  "switch ('a#b') { a#b { Invoke-ProbeA } }",
]

test.each(supported)("accepts supported PowerShell syntax without an opaque escape hatch: %s", (source) => {
  expect(ShellScan.scanPowerShell(source).kind).toBe("scanned")
})

const fixtures = [
  ...supported,
  ...[
    "$result = Invoke-ProbeA; Invoke-ProbeB",
    "$result = (Invoke-ProbeA); Invoke-ProbeB",
    "[string]$result = Invoke-ProbeA; Invoke-ProbeB",
    "if (Invoke-ProbeA) { Invoke-ProbeB } else { Invoke-ProbeC }",
    "foreach ($item in (Invoke-ProbeA)) { Invoke-ProbeB }",
    "foreach ($item in Invoke-ProbeA) { Invoke-ProbeB }",
    "for ($i=0; $i -lt 2; $i++) { Invoke-ProbeB }",
    "while (Invoke-ProbeA) { Invoke-ProbeB; break }",
    "do { Invoke-ProbeB } until ($true)",
    "function Get-Probe { param($x); Invoke-ProbeB }; Invoke-ProbeA",
    "function Get-Probe($x = (Invoke-ProbeA)) { Invoke-ProbeB }",
    "try { Invoke-ProbeA } catch { Invoke-ProbeB } finally { Invoke-ProbeC }",
    "$x = @{ first = Invoke-ProbeA; second = @(Invoke-ProbeB; Invoke-ProbeC) }",
    "Invoke-ProbeA @(Invoke-ProbeB; Invoke-ProbeC)",
    'Invoke-ProbeA "$(Invoke-ProbeB "$(Invoke-ProbeC)")"',
    "Invoke-ProbeA <# <# ignored } #> #> literal; Invoke-ProbeB",
    '& "Inv`oke-ProbeA"; Invoke-ProbeB',
    'Invoke-ProbeBlock { & "Invoke-ProbeA" literal#value; Invoke-ProbeB }',
    'Invoke-ProbeBlock { . "Invoke-ProbeA" literal#value; Invoke-ProbeB }',
    "Invoke-ProbeBlock { ${probe}# ignored\nInvoke-ProbeB }",
    "Invoke-ProbeBlock { $result = Invoke-ProbeA literal#value; Invoke-ProbeB }",
    "Invoke-ProbeA $probe[$(Invoke-ProbeB)]",
    'Invoke-ProbeA "tab`tnewline`n`u{0041}"; Invoke-ProbeB',
    "Invoke-ProbeA |\n\n# comment\nForEach-Object { Invoke-ProbeB }",
  ],
  ...[
    "1",
    "+1",
    "-1",
    ".1",
    "0x1",
    "0b1",
    "1L",
    "1kb",
    "1.0",
    "1+1",
    "1..2",
    "-not 1",
    "-bnot 1",
    "!1",
    "!!1",
    ",1",
    "-join 1",
    "\u2013not 1",
    "\u2014not 1",
    "\u2015not 1",
    "\u2013join 1",
    "\u2014join 1",
    "\u2015join 1",
    "'x' -eq 1",
    '"x" -eq 1',
    "{} -eq 1",
  ].flatMap((expression) => [
    `${expression}#'\nInvoke-ProbeB\n#'`,
    `Invoke-ProbeBlock { ${expression}#} '\nInvoke-ProbeB\n} #'`,
  ]),
  ...[
    "$null",
    "$probe",
    "$HOME",
    "${probe}",
    "$env:PATH",
    "$true",
    "$false",
    "1",
    "1.0",
    "1kb",
    "0x1",
    "-1",
    "x2>&1",
    "x6>&1",
    ">$null",
    "> $null",
    "'x'>$null",
  ].flatMap((prefix) => [
    `Invoke-ProbeA ${prefix}#'\nInvoke-ProbeB\n#'`,
    `Invoke-ProbeBlock { Invoke-ProbeA ${prefix}#} '\nInvoke-ProbeB\n} #'`,
  ]),
  ...[" ", "\t", "\v", "\f", "\u0085", "\u00a0", "\u2000", "\u2028", "\u2029", "\ufeff"].flatMap((space) => [
    `Invoke-ProbeA \`${space}#'\nInvoke-ProbeB\n#'`,
    `Invoke-ProbeBlock { Invoke-ProbeA 2>&1\`${space}#} '\nInvoke-ProbeB\n} #'`,
  ]),
  ...Array.from({ length: 2048 }, (_, index) => {
    const tokens = [
      "x",
      " ",
      "\t",
      "\r",
      "\n",
      ";",
      "|",
      "'",
      '"',
      "''",
      '""',
      "#",
      "--%",
      "`",
      "{",
      "}",
      "2>&1",
      "Invoke-ProbeC",
    ]
    let seed = index + 1
    const body = Array.from({ length: 8 }, () => {
      seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0
      return tokens[(seed >>> 16) % tokens.length]
    }).join("")
    return index % 2
      ? `Invoke-ProbeA ${body}\nInvoke-ProbeB\n# '`
      : `Invoke-ProbeBlock { Invoke-ProbeA ${body}\nInvoke-ProbeB\n} # '`
  }),
  ...["&", "."].flatMap((operator) =>
    ["'Invoke-ProbeA'", '"Invoke-ProbeA"'].flatMap((head) =>
      ["argument", "'argument'", '"argument"', "#ignored", "--% '"].map(
        (tail) => `${operator} ${head}${tail}\nInvoke-ProbeB\n# '`,
      ),
    ),
  ),
  ...["'", '"', "\u2018", "\u2019", "\u201c", "\u201d"].flatMap((open) =>
    ["'", '"', "\u2018", "\u2019", "\u201c", "\u201d"].flatMap((close) =>
      ["", "literal", "`", "'", '"', "''", '""', "{", "}", "#", "--%", "$(Invoke-ProbeB)"].flatMap((content) => [
        `Invoke-ProbeA ${open}${content}${close}; Invoke-ProbeB; Invoke-ProbeC '${content}'`,
        `Invoke-ProbeBlock { Invoke-ProbeA ${open}${content}${close}; Invoke-ProbeB }; Invoke-ProbeC '${content}'`,
      ]),
    ),
  ),
  ...["", "literal", "'quoted'", '"quoted"', "{}"].flatMap((prefix) =>
    ["#ignored", "<#ignored#>", "--% 'ignored", '--% "ignored'].flatMap((tail) =>
      [";", "|", "\r", "\n", "\r\n"].map(
        (separator) => `Invoke-ProbeA ${prefix}${tail}${separator}Invoke-ProbeB${separator}Invoke-ProbeC`,
      ),
    ),
  ),
  ...["''", "'x'", '"x"', "{}", "2>&1", ""#;

//! Rust counterpart of the TypeScript module `romacode/packages/core/test/shell-parse-compatibility.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Effect } from "effect"
//   import os from "os"
//   import path from "path"
//   import { ShellParse } from "../src/shell/parse.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("portable shell parser compatibility", () => {
const compatibilityCases: Array<[string, string, Record<string, string>, ShellParse.Result]> = [
    ["bash", "echo $((1+1))", {}, { commands: [{ resource: "echo $((1+1))", save: "echo *" }], directories: [] }],
    [
      "bash",
      "echo $((1 + $(printf hidden)))",
      {},
      {
        commands: [
          { resource: "echo $((1 + $(printf hidden)))", save: "echo *" },
          { resource: "printf hidden", save: "printf *" },
        ],
        directories: [],
      },
    ],
    ["bash", "cd ~/project", {}, { commands: [], directories: [path.join(os.homedir(), "project")] }],
    ["bash", "cd src&&cd..", {}, { commands: [{ resource: "cd..", save: "cd.. *" }], directories: ["src"] }],
    [
      "bash",
      "cd src && cd .. && git status",
      {},
      { commands: [{ resource: "git status", save: "git status *" }], directories: ["src", ".."] },
    ],
    ["zsh", "git status", {}, { commands: [{ resource: "git status", save: "git status *" }], directories: [] }],
    ["fish", "git status", {}, { commands: [{ resource: "git status", save: "git status *" }], directories: [] }],
    [
      "bash",
      "git status",
      { BASH_ENV: "/startup" },
      { commands: [{ resource: "git status", save: "git status *" }], directories: [] },
    ],
    [
      "bash",
      "git status",
      { "BASH_FUNC_cd%%": "() { :; }" },
      { commands: [{ resource: "git status", save: "git status *" }], directories: [] },
    ],
    [
      "bash",
      "cd $HOME; pwd",
      { HOME: "/session-home" },
      {
        commands: [
          { resource: "cd $HOME", save: "cd *" },
          { resource: "pwd", save: "pwd *" },
        ],
        directories: [],
      },
    ],
    [
      "bash",
      "cd; pwd",
      { HOME: "/session-home" },
      {
        commands: [
          { resource: "cd", save: "cd *" },
          { resource: "pwd", save: "pwd *" },
        ],
        directories: [],
      },
    ],
    [
      "bash",
      'target=/outside; cd "$target"; pwd',
      {},
      {
        commands: [
          { resource: 'cd "$target"', save: "cd *" },
          { resource: "pwd", save: "pwd *" },
        ],
        directories: [],
      },
    ],
    [
      "bash",
      "cd 'src dir' && git status",
      {},
      { commands: [{ resource: "git status", save: "git status *" }], directories: ["src dir"] },
    ],
    ["bash", 'cd "src dir"; cd escaped\\ space', {}, { commands: [], directories: ["src dir", "escaped space"] }],
    [
      "bash",
      "cd '$HOME'; cd '~/outside'",
      {},
      { commands: [], directories: ["$HOME", path.join(os.homedir(), "outside")] },
    ],
    ["bash", 'g""it status', {}, { commands: [{ resource: 'g""it status', save: 'g""it *' }], directories: [] }],
    [
      "bash",
      'npm "run" test',
      {},
      { commands: [{ resource: 'npm "run" test', save: 'npm "run" *' }], directories: [] },
    ],
    ["bash", "git '*'", {}, { commands: [{ resource: "git '*'", save: "git '*' *" }], directories: [] }],
    [
      "bash",
      "FOO=bar git status",
      {},
      { commands: [{ resource: "FOO=bar git status", save: "git status *" }], directories: [] },
    ],
    [
      "bash",
      "HOME=/outside; cd; pwd",
      {},
      {
        commands: [
          { resource: "cd", save: "cd *" },
          { resource: "pwd", save: "pwd *" },
        ],
        directories: [],
      },
    ],
    ["bash", "CDPATH=/outside cd child", {}, { commands: [], directories: ["child"] }],
    [
      "bash",
      "cd child; pwd",
      { CDPATH: "/outside" },
      { commands: [{ resource: "pwd", save: "pwd *" }], directories: ["child"] },
    ],
    ["bash", "cd /workspace > output", {}, { commands: [], directories: ["/workspace"] }],
    [
      "bash",
      "export X=value; unset X; git status",
      {},
      { commands: [{ resource: "git status", save: "git status *" }], directories: [] },
    ],
    [
      "bash",
      "printf ok && git status > output",
      {},
      {
        commands: [
          { resource: "printf ok", save: "printf *" },
          { resource: "git status > output", save: "git status *" },
        ],
        directories: [],
      },
    ],
    [
      "bash",
      "printf ok | cat < input > output",
      {},
      {
        commands: [
          { resource: "printf ok", save: "printf *" },
          { resource: "cat < input > output", save: "cat *" },
        ],
        directories: [],
      },
    ],
    [
      "bash",
      "cd -- -/../../../etc; pwd",
      {},
      { commands: [{ resource: "pwd", save: "pwd *" }], directories: ["-/../../../etc"] },
    ],
    [
      "bash",
      "cd -; pushd; popd; pwd",
      {},
      {
        commands: [
          { resource: "cd -", save: "cd *" },
          { resource: "pushd", save: "pushd *" },
          { resource: "popd", save: "popd *" },
          { resource: "pwd", save: "pwd *" },
        ],
        directories: [],
      },
    ],
    [
      "bash",
      "command cd /outside; builtin cd /elsewhere",
      {},
      {
        commands: [
          { resource: "command cd /outside", save: "command *" },
          { resource: "builtin cd /elsewhere", save: "builtin *" },
        ],
        directories: ["/outside", "/elsewhere"],
      },
    ],
    [
      "pwsh",
      "Get-ChildItem | ForEach-Object { Write-Output $_ }",
      {},
      {
        commands: [
          { resource: "Get-ChildItem", save: "Get-ChildItem *" },
          { resource: "ForEach-Object { Write-Output $_ }", save: "ForEach-Object *" },
          { resource: "Write-Output $_", save: "Write-Output *" },
        ],
        directories: [],
      },
    ],
    [
      "pwsh",
      "ForEach-Object { Remove-Item victim }",
      {},
      { commands: [{ resource: "Remove-Item victim", save: "Remove-Item *" }], directories: [] },
    ],
    [
      "pwsh",
      "Set-Location -LiteralPath '../outside'; Get-ChildItem",
 "#;

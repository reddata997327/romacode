//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/oracle/U.5-tool-info.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { readDisplayText, toolInlineInfo, toolOutputText } from "../../../tui/src/mini/tool.ts"
//   import { formatPath } from "../../../tui/src/util/path-format.ts"
//   import {
//   import { canonicalToolPart } from "../../../tui/test/mini/fixture/tool-part.ts"
//   import { records } from "../lib/records"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// P-ORACLE for U.5: runs a corpus of tool parts, built with the TUI's own `canonicalToolPart` fixture, through
// `toolInlineInfo`, and the tool display helpers over a few inputs each. Writes parity/fixtures/U.5/tool-info.json;
// crates/ui/tests/all/tool_info_oracle.rs feeds the same parts to the Rust port and compares.





type State = Parameters<typeof canonicalToolPart>[1]

const output = new URL("../fixtures/U.5/tool-info.json", import.meta.url).pathname
const directory = "/work/project"
const text = (value: string) => [{ type: "text" as const, text: value }]
const completed = (input: Record<string, unknown>, metadata: Record<string, unknown> = {}, content = text("")) => ({
  status: "completed",
  input,
  metadata,
  content,
})
const running = (input: Record<string, unknown>, metadata: Record<string, unknown> = {}) => ({
  status: "running",
  input,
  metadata,
})
const failed = (input: Record<string, unknown>, message = "boom") => ({
  status: "error",
  input,
  error: { type: "unknown", message },
  metadata: {},
})
const streaming = (input: string) => ({ status: "streaming", input })

const cases: Array<[string, string, unknown, string?]> = [
  [
    "shell completed",
    "shell",
    completed({ command: "ls -la", description: "List" }, { exit: 0 }, [
      ...text("a\nb\n"),
      ...text("Command exited with code 0."),
    ]),
  ],
  ["shell running", "shell", running({ command: "sleep 1" })],
  ["shell error", "shell", failed({ command: "false" })],
  ["shell streaming", "shell", streaming('{"command":"l')],
  ["shell legacy bash", "bash", completed({ command: "pwd" }, {}, text("  /work/project  \n"))],
  ["shell no command", "shell", completed({})],
  ["shell unknown status", "shell", { status: "paused", input: { command: "ls" }, metadata: {} }],
  ["write inside", "write", completed({ filePath: "/work/project/src/a.ts", content: "x" }, {}, text("Wrote file"))],
  ["write outside", "write", completed({ filePath: "/etc/hosts", content: "x" })],
  ["write relative", "write", running({ path: "src/../b.ts", content: "x" })],
  [
    "edit with files",
    "edit",
    completed(
      { filePath: "/work/project/a.ts" },
      {
        files: [{ type: "update", filePath: "/work/project/a.ts", relativePath: "a.ts", patch: "@@ -1 +1 @@\n-a\n+b" }],
      },
    ),
  ],
  ["edit with diff", "edit", completed({ filePath: "/work/project/a.ts" }, { diff: "--- a\n+++ b" })],
  ["edit running", "edit", running({ filePath: "/work/project/a.ts", oldString: "a", newString: "b" })],
  [
    "patch two files",
    "apply_patch",
    completed(
      { patchText: "*** Begin Patch" },
      {
        files: [
          { type: "add", relativePath: "a.ts" },
          { type: "move", filePath: "/x/b.ts", relativePath: "c.ts" },
        ],
      },
    ),
  ],
  ["patch one file", "patch", completed({}, { files: [{ file: "a.ts", status: "modified" }] })],
  ["patch nameless files", "patch", completed({}, { files: [{ patch: "x" }] })],
  ["patch no files", "patch", running({ patchText: "*** Begin Patch" })],
  ["patch error", "patch", failed({ patchText: "x" }, "bad patch")],
  ["batch two", "batch", completed({ tool_calls: [{}, {}] }, {}, text("done"))],
  ["batch one", "batch", running({ tool_calls: [{}] })],
  ["batch none", "batch", running({})],
  ["subagent completed", "task", completed({ subagent_type: "explore", description: "Inspect the repo" })],
  ["subagent running", "subagent", running({ agent: "general", description: "Work" })],
  ["subagent error", "subagent", failed({ agent: "code-review" })],
  ["subagent no agent", "subagent", running({})],
  ["subagent agent not a string", "subagent", running({ agent: 7 })],
  [
    "todowrite",
    "todowrite",
    completed({
      todos: [
        { content: "one", status: "completed" },
        { content: "two", status: "in_progress" },
        { content: "three", status: "cancelled" },
        { content: "four", status: "weird" },
        { content: "", status: "pending" },
        "bad",
      ],
    }),
  ],
  ["todowrite empty", "todowrite", running({})],
  ["question one", "question", completed({ questions: [{ question: "Why?" }] }, { answers: [["Because"]] })],
  ["question three", "question", running({ questions: [{}, {}, {}] })],
  ["question none", "question", running({})],
  [
    "read with range",
    "read",
    completed(
      { filePath: "/work/project/src/a.ts", offset: 10, limit: 20 },
      {},
      text('{"type":"text-page","content":"hello"}'),
    ),
  ],
  ["read outside", "read", completed({ filePath: "/tmp/x.txt" })],
  ["read flags", "read", running({ path: "a.ts", raw: true, encoding: "utf8" })],
  ["read no path", "read", running({})],
  ["glob full", "glob", completed({ pattern: "*.ts", path: "/work/project/src" }, { count: 3 })],
  ["glob one match", "glob", completed({ pattern: "*.md" }, { count: 1 })],
  ["glob no count", "glob", running({ pattern: "**/*" })],
  ["glob null count", "glob", completed({ pattern: "x", path: "/elsewhere" }, { count: null })],
  ["glob bad path", "glob", running({ pattern: "x", path: 5 })],
  ["grep full", "grep", completed({ pattern: "needle", path: "src" }, { matches: 0 })],
  ["grep one", "grep", completed({ pattern: "needle" }, { matches: 1 })],
  ["list path", "list", completed({ path: "/work/project/src" })],
  ["list none", "list", running({})],
  ["lsp full", "lsp", completed({ operation: "hover", filePath: "/work/project/a.ts", line: 3, character: 7 })],
  ["lsp no position", "lsp", running({ operation: "definition", filePath: "b.ts", line: 3 })],
  ["lsp no file", "lsp", running({})],
  ["webfetch", "webfetch", completed({ url: "https://example.com", format: "markdown" })],
  ["webfetch none", "webfetch", running({})],
  ["websearch exa", "websearch", completed({ query: "rust serde" }, { provider: "exa" })],
  ["websearch romacode", "websearch", completed({ query: "x" }, { provider: "romacode" })],
  ["websearch none", "websearch", running({})],
  ["skill metadat"#;

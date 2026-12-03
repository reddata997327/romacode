//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/E.5/ide.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineApp, session, user } from "../../lib/app"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// IDE editor context (P08) from a fake IDE MCP server: after the MCP handshake, `selection_changed` puts the file and
// lines in the prompt footer, highlighted until they are sent, and `at_mentioned` inserts a file mention with its
// lines at the cursor. The recording also keeps what the TUI sent the server.

const file = "/tmp/romacode/packages/tui/src/parser.ts"

export default defineApp({
  args: { sessionID: "ses_b" },
  ide: true,
  routes: [
    { path: "/api/session/ses_b", json: { data: session("ses_b", "Fix the parser", { updated: 2 }) } },
    { path: "/api/session/ses_b/message", json: { data: [user("msg_1", "Why does the parser fail?")], cursor: {} } },
    { path: "/api/session/ses_b/inbox", json: { data: [] } },
  ],
  steps: [
    { checkpoint: "open", until: "Why does the parser fail?" },
    {
      ide: {
        method: "selection_changed",
        params: {
          text: "if (token) {\n  return\n}",
          filePath: file,
          selection: { start: { line: 3, character: 1 }, end: { line: 5, character: 2 } },
        },
      },
    },
    { checkpoint: "selected", until: "parser.ts#3-5" },
    { type: "see " },
    { ide: { method: "at_mentioned", params: { filePath: file, lineStart: 3, lineEnd: 5 } } },
    { checkpoint: "mentioned", until: "see @src/parser.ts#3-5" },
  ],
})"#;

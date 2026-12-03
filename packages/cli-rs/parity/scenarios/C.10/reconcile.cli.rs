//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/reconcile.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { assistant, server } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ContentItem {
    pub type: String,
    pub text: String,
    pub id: String,
    pub name: String,
    pub state: String,
    pub time: String,
}

pub fn content() -> Vec<ContentItem> {
    vec![
        ContentItem { type: "reasoning", text: "hmm", id: "", name: "", state: "", time: "" },
        ContentItem { type: "text", text: "From the list.", id: "", name: "", state: "", time: "" },
        ContentItem { type: "tool", text: "", id: "call_9", name: "glob", state: "{\"status\": \"completed\", \"input\": {\"pattern\": \"*.ts\"}, \"metadata\": {\"count\": 2}, \"content\": [{\"type\": \"text\", \"text\": \"a.ts\\nb.ts\"}]}", time: "{\"created\": 14, \"ran\": 15, \"completed\": 16}" },
    ]
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The live stream carries only the promotion: text, reasoning (hidden without --thinking), a tool and the
// step come from the message list after the wait.


export default defineCli({
  args: ["run", "hello"],
  server: server({ messages: [assistant(content)] }),
})"#;

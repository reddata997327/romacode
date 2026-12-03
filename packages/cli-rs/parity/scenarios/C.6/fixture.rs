//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.6/fixture.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Route } from "../../lib/fake-server"
//   import { location } from "../C.5/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ServersItem {
    pub name: String,
    pub status: String,
    pub integrationID: String,
}

pub fn servers() -> Vec<ServersItem> {
    vec![
        ServersItem { name: "linear", status: "{\"status\": \"needs_auth\", \"error\": \"Unauthorized\"}", integrationID: "mcp-linear" },
        ServersItem { name: "github", status: "{\"status\": \"connected\"}", integrationID: "mcp-github" },
        ServersItem { name: "filesystem", status: "{\"status\": \"connected\"}", integrationID: "" },
        ServersItem { name: "broken", status: "{\"status\": \"failed\", \"error\": \"spawn ENOENT\"}", integrationID: "" },
        ServersItem { name: "Sentry", status: "{\"status\": \"disabled\"}", integrationID: "" },
        ServersItem { name: "slow", status: "{\"status\": \"pending\"}", integrationID: "" },
    ]
}
// Original TypeScript signature (returns Route).
pub fn mcpRoute(_data: String /* unknown[] = servers */) {
    // return { path: "/api/mcp", json: { location, data } }
}
pub const commented: &str = "{\n  // Project config\n  \"$schema\": \"https://github.com/reddata997327/romacode/config.json\",\n  \"mcp\": {\n    \"servers\": {\n      /* keep me */\n      \"existing\": { \"type\": \"local\", \"command\": [\"node\", \"server.js\"] }\n    }\n  },\n  \"theme\": \"dark\", // trailing comment\n}\n";

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// MCP servers and routes the C.6 (`mcp`) scenarios share; the integrations are C.5's.




// A project config with comments and a server already in place, as people write them."#;

//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/claude-agent/tools/names.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createHash } from "node:crypto"
//   import type { LanguageModelV3FunctionTool } from "@ai-sdk/provider"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const PREFIX: &str = "mcp__romacode__";
pub fn short(_name: String) {
    // const limit = 64 - PREFIX.length
    //   if (name.length <= limit && /^[a-zA-Z0-9_-]+$/.test(name)) return name
    //   const hash = createHash("sha256").update(name).digest("hex").slice(0, 10)
    //   return name.replace(/[^a-zA-Z0-9_-]/g, "_").slice(0, limit - 11) + "_" + hash
}
pub fn original(_name: String, _tools: Vec<String /* readonly LanguageModelV3FunctionTool */>) {
    // return tools.find((tool) => PREFIX + short(tool.name) === name)?.name
}
pub fn description(_tool: LanguageModelV3FunctionTool) {
    // const text = tool.description ?? ""
    //   if (tool.name !== "subagent" || text.length <= DESCRIPTION_LIMIT) return text.slice(0, DESCRIPTION_LIMIT)
    //   // The subagent list comes last in a long description, so move it first to keep it after the cut.
    //   const agents = text.indexOf("Available subagents:")
    //   if (agents === -1) return text.slice(0, DESCRIPTION_LIMIT)
    //   return (text.slice(agents) + "\n\n" + text.slice(0, agents)).slice(0, DESCRIPTION_LIMIT)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Undefined for a tool we did not offer. Claude Code answers those calls itself, without our hooks or server.


// Claude Code cuts each MCP tool description at this many characters.
const DESCRIPTION_LIMIT = 2048"#;

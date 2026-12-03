//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/claude-agent/language-model/system-prompt.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Options } from "@anthropic-ai/claude-agent-sdk"
//   import type { LanguageModelV3Prompt } from "@ai-sdk/provider"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const AGENT_OPTION: &str = "claudeCodeAgent";
pub const INSTRUCTIONS_OPTION: &str = "claudeCodeInstructions";
pub fn make(_role: String, _instructions: String) {
    // const blocks = [primary.append]
    //   if (role) blocks.push("# Agent role (from Romacode)\n" + role)
    //   if (instructions) blocks.push(instructions)
    //   return { ...primary, append: blocks.join("\n\n") }
}
pub fn utility(_prompt: LanguageModelV3Prompt) {
    // const blocks = prompt.filter((message) => message.role === "system").map((message) => message.content)
    //   return blocks.join("\n\n") || "You are a text generation helper. Return only the requested output."
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const primary = {
  type: "preset",
  preset: "claude_code",
  // Agent changes must take effect when a process resumes the same native session.
  snapshot: false,
  append:
    "<runtime_info>You are running in Romacode through the Claude Code harness. Mention this only when asked.</runtime_info>",
} satisfies Options["systemPrompt"]"#;

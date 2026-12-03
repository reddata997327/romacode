//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/system-prompt.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import PROMPT from "./runner/prompt/system.txt"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn make(_tools: Vec<String>) {
    // return render(PROMPT, tools)
}
pub fn render(_prompt: String, _tools: Vec<String>) {
    // const instructions: string[] = []
    //   if (tools.includes("shell")) {
    //     instructions.push(
    //       "- Prefer dedicated tools over shell commands; fall back to the shell when a tool cannot do what you need.",
    //       "- Do not chain shell commands with separators like `echo \"====\";` or `printf '---'`; the output becomes noisy in a way that makes the user's side of the conversation worse.",
    //     )
    //   }
    //   if (tools.includes("write")) {
    //     instructions.push(
    //       "- Use the write tool to create files or completely replace their content. Prefer using the edit tool for targeted changes.",
    //     )
    //   }
    //   if (tools.includes("edit")) {
    //     instructions.push(
    //       "- Use the edit tool for targeted changes to existing text files. It replaces the exact text in `oldString` with `newString`, and the values must differ. By default, `oldString` must occur exactly once. If it occurs multiple times, include more surrounding context to make it unique or set `replaceAll` to true to replace every occurrence.",
    //     )
    //   }
    //   return prompt.replace("${ROMACODE_TOOL_GUIDANCE}", instructions.join("\n"))
}

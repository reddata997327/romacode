//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/provider/claude-agent/lib/fake-io.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ClaudeIO } from "@romacode/core/plugin/provider/claude-agent/claude/io"
//   import type { FakeClaude } from "./fake-claude"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const EXECUTABLE: &str = "/fake/bin/claude";
// Original TypeScript signature (returns ClaudeIO.Interface).
pub fn make(_input______readonly_claude__FakeClaude_Fake___readonly_env___Record_string__string___undefined___: String) {
    // return {
    //     spawn: input.claude.spawn,
    //     which: () => EXECUTABLE,
    //     env: () => input.env ?? {},
    //     sessionExists: async () => true,
    //     fork: input.claude.fork,
    //     remove: input.claude.remove,
    //   }
}

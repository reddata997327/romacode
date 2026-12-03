//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/mini/fixture/tool-part.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { SessionMessageAssistantTool } from "@romacode/client/promise"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns SessionMessageAssistantTool).
pub fn canonicalToolPart(_name: String, _state: String /* SessionMessageAssistantTool["state"] */, _id______name__1_: String) {
    // return {
    //     type: "tool",
    //     id,
    //     name,
    //     state,
    //     time:
    //       state.status === "streaming"
    //         ? { created: 1 }
    //         : state.status === "completed" || state.status === "error"
    //           ? { created: 1, ran: 1, completed: 2 }
    //           : { created: 1, ran: 1 },
    //   }
}

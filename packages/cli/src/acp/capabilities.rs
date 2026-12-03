//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/acp/capabilities.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ClientCapabilities } from "@agentclientprotocol/sdk"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ChildSessionUpdates: &str = "romacode/child-session-updates";
pub type Capabilities = String /* ReturnType<typeof parse> */; // original: type Capabilities = ReturnType<typeof parse>
pub fn parse(_client: ClientCapabilities) {
    // const elicitation = client?.elicitation
    //   const compaction = client?.session?.compaction
    //   return {
    //     childSessionUpdates: client?._meta?.[ChildSessionUpdates] === true,
    //     formElicitation: elicitation?.form !== undefined && elicitation.form !== null,
    //     compaction: compaction !== undefined && compaction !== null,
    //   }
}

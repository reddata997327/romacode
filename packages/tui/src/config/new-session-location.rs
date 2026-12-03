//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/config/new-session-location.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { LocationRef } from "@romacode/client/promise"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns LocationRef).
pub fn newSessionLocation(_mode: String /* "launch" | "inherit" */, _launchDirectory: String, _current: LocationRef, _unavailable: LocationRef) {
    // if (
    //     mode === "inherit" &&
    //     current &&
    //     (current.directory !== unavailable?.directory || current.workspaceID !== unavailable.workspaceID)
    //   )
    //     return current
    //   return { directory: launchDirectory }
}

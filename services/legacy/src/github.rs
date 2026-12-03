//! Rust counterpart of the TypeScript module `romacode/services/legacy/src/github.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { JWTPayload } from "jose"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn parseRepositoryClaim(_payload: JWTPayload) {
    // const claim = payload.repository
    //   if (typeof claim !== "string") throw new Error("Repository claim is missing")
    //
    //   const parts = claim.split("/")
    //   if (parts.length !== 2 || !parts[0] || !parts[1]) throw new Error("Repository claim is invalid")
    //
    //   const id = payload.repository_id
    //   return {
    //     owner: parts[0],
    //     repo: parts[1],
    //     id: typeof id === "string" && /^\d+$/.test(id) ? Number(id) : undefined,
    //   }
}

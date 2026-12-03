//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/util/error.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn errorMessage(_error: String) {
    // if (error instanceof Error) return error.message
    //   if (typeof error === "object" && error !== null && "message" in error && typeof error.message === "string") {
    //     return error.message
    //   }
    //   return String(error)
}

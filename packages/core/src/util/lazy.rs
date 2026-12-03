//! Rust counterpart of the TypeScript module `romacode/packages/core/src/util/lazy.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn lazy(_fn: String /* () => T */) {
    // let value: T | undefined
    //   let loaded = false
    //
    //   return (): T => {
    //     if (loaded) return value as T
    //     loaded = true
    //     value = fn()
    //     return value as T
    //   }
}

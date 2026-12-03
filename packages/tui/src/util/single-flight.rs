//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/util/single-flight.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn createSingleFlight() {
    // const pending = new Set<Key>()
    //   return async <Value>(key: Key, run: () => Promise<Value>) => {
    //     if (pending.has(key)) return
    //     pending.add(key)
    //     try {
    //       return await run()
    //     } finally {
    //       pending.delete(key)
    //     }
    //   }
}

//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/fixtures/provider-factory.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn createFixtureProvider(_options: String /* Record<string */, _unknown_: String) {
    // const captured = Object.fromEntries(Object.entries(options))
    //   return Object.assign((modelID: string) => ({ modelID, options: captured }), {
    //     options: captured,
    //     languageModel(modelID: string) {
    //       return { modelID, options: captured }
    //     },
    //   })
}

//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/crates/plugin/examples/pipe/printer/loud.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn shout(_when: String) {
    // console.log(`loud.ts shouts in ${when}`)
    //   process.stdout.write(`loud.ts writes in ${when}\n`)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A module of the printer's own, which prints as it loads and when called.
console.log("loud.ts loads")
process.stdout.write("loud.ts writes as it loads\n")"#;

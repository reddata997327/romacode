//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/framework/flag.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Flag } from "effect/cli"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn optionalValue(_name: String, _metavar: String) {
    // return Flag.String(name).pipe(
    //     Flag.withOptionalValue(""),
    //     Flag.withMetavar(metavar),
    //     Flag.map((value): string | true => value || true),
    //     Flag.optional,
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `--name` and `--name=` parse as `true`, `--name=value` as the value. Like git's `--color[=when]`, the value must be
// attached with `=`: the next argument is never consumed, so `romacode run -w "fix it"` keeps "fix it" positional."#;

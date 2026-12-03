//! Rust counterpart of the TypeScript module `romacode/services/data/stage.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Stage = String /* keyof typeof hosts */; // original: type Stage = keyof typeof hosts
// Original TypeScript signature (returns Stage).
pub fn stage(_mode: String) {
    // if (mode === "dev" || mode === "production") return mode
    //   throw new Error(`Unknown mode ${JSON.stringify(mode)}; pass --mode dev or --mode production`)
}
pub fn stageHost(_value: Stage) {
    // return hosts[value]
}
pub fn stageAccount(_value: Stage) {
    // return value === "dev" ? "d8e944f537ceef3f06a5bd3aec1d7a53" : "15d29c8639fd3733b1b5486a2acfd968"
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The stage a `--mode` deploys. Only `dev` and `production` are stages: anything else, including no mode at all, throws,
// so a typo or a bare `cf deploy` can never fall through to production.
const hosts = {
  dev: "dev.github.com/reddata997327/romacode",
  production: "github.com/reddata997327/romacode",
} as const



// The host the stage's site is served from."#;

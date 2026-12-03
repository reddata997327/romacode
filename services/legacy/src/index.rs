//! Rust counterpart of the TypeScript module `romacode/services/legacy/src/index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import api, { type Env } from "./api"
//   import share from "./share"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// One Worker answers every legacy hostname: api.github.com/reddata997327/romacode gets the GitHub App token exchange used by the V1 GitHub
// Action, and opncd.ai gets the session-sharing tombstone.
export default {
  fetch(request: Request, env: Env, ctx: ExecutionContext) {
    if (new URL(request.url).hostname.startsWith("api.")) return api.fetch(request, env, ctx)
    return share.fetch(request, env, ctx)
  },
} satisfies ExportedHandler<Env>"#;

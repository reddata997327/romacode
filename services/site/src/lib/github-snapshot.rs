//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/github-snapshot.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct GithubRelease {
    pub tag_name: String,
    pub name: String,
    pub body: String,
    pub published_at: String /* string | null */,
    pub html_url: String,
}
pub type GithubRepo = String /* { stars?: number */; // original: type GithubRepo = { stars?: number
pub type GithubSnapshot = String /* { time?: string */; // original: type GithubSnapshot = { time?: string
// Original TypeScript signature (async in the original, returns Promise<GithubSnapshot>).
pub fn githubSnapshot() {
    // const load = Object.values(files)[0]
    //   if (!load) return {}
    //   return load().catch(() => ({}))
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// What GitHub said at build time (script/github-snapshot.ts writes github-snapshot.json, which is
// not committed). Pages fall back to it when a new Worker isolate has nothing better and GitHub
// doesn't answer quickly, so no render waits on GitHub. Loaded only on that path.

/** A release as GitHub's API lists it, with only the fields the site reads. */
/** The repo numbers: `order` is the allowlisted contributor ids in GitHub's contribution order. */
 contributors?: number; order?: number[] }

 repo?: GithubRepo; releases?: GithubRelease[] }

const files = import.meta.glob<GithubSnapshot>("./github-snapshot.json", { import: "default" })"#;

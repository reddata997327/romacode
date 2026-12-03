//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/github.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { query } from "@solidjs/router"
//   import { employees, faces, pinned } from "~/lib/contributor-faces"
//   import { githubSnapshot, type GithubRepo } from "~/lib/github-snapshot"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Contributor = String /* { login: string */; // original: type Contributor = { login: string
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RepoStats {
    pub stars: Option<f64>,
    pub contributors: Option<f64>,
    pub people: Vec<Contributor>,
}
// Original TypeScript signature (async in the original, returns Promise<RepoStats>).
pub fn loadRepoStats() {
    // return stats((await githubSnapshot()).repo ?? {})
}
pub const github_SOURCE: &str = r#"query(async () => {
  "use server"
  const stats = await loadRepoStats()
  return { stars: stats.stars, contributors: stats.contributors ?? 0 }
}, "github")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const repoStats_SOURCE: &str = r#"query(async () => {
  "use server"
  return loadRepoStats()
}, "repo-stats")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"avatar: string }

// What GitHub said at build time. `order` is the allowlisted user ids in GitHub's contribution order.
type Live = GithubRepo

/**
 * Repo numbers for the site, from the build-time snapshot (script/github-snapshot.ts): the Worker
 * never calls GitHub's API for them and holds no GitHub token. Without a snapshot the fields are
 * left out and pages show the config's numbers. The avatars never need it.
 */


// The allowlist as the wall shows it: pinned first, then the other employees, then everyone else.
// Past the pinned ones, each group follows GitHub's live contribution order, or the stored counts
// without it, and allowlisted people missing from the live list go last in their group. Avatars
// come straight from the user id, so they show even when the API doesn't answer.
function stats(live: Live): RepoStats {
  const group = (id: number) => (pinned.includes(id) ? 0 : employees.includes(id) ? 1 : 2)
  const position = (id: number) => {
    const pin = pinned.indexOf(id)
    if (pin !== -1) return pin - pinned.length
    const index = live.order?.indexOf(id) ?? -1
    return index === -1 ? Number.MAX_SAFE_INTEGER : index
  }
  const people = faces
    .toSorted(
      (a, b) => group(a.id) - group(b.id) || position(a.id) - position(b.id) || b.contributions - a.contributions,
    )
    // The most the open source proof's two rows show at any width: 21 columns, at 1248px wide.
    .slice(0, 42)
    .map((face) => ({
      login: face.login,
      avatar: face.avatar ?? `https://avatars.githubusercontent.com/u/${face.id}?v=4`,
    }))
  return { stars: live.stars, contributors: live.contributors, people }
}

/** Everything the home page's open source proof shows. */"#;

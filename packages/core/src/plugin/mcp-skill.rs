//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/mcp-skill.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { define } from "@romacode/plugin/effect/plugin"
//   import { Hash } from "@romacode/util/hash"
//   import { Effect, Stream } from "effect"
//   import { Bus } from "../bus.js"
//   import type { McpClient } from "../mcp/client.js"
//   import { McpError } from "../mcp/errors.js"
//   import { Mcp } from "../mcp/index.js"
//   import { AbsolutePath } from "../schema.js"
//   import { Skill } from "../skill.js"
//   import { SkillDiscovery } from "../skill/discovery.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Plugin_SOURCE: &str = r#"define({
  id: "romacode.mcp.skill",
  effect: Effect.fn(function* () {
    const mcp = yield* Mcp.Service
    const bus = yield* Bus.Service
    const skills = yield* Skill.Service
    const state = {
      listed: yield* accept(yield* mcp.skills()),
      // Skills servers confirmed by URI without listing them, until that server's skills change.
      confirmed: [] as Served[],
      // The ID each skill was registered under, by server and URI.
      registered: new Map<string, Skill.ID>(),
    }
    const key = (server: string, uri: string) => `${server} ${uri}`

    const resolve: Skill.Resolver = (id) =>
      Effect.gen(function* () {
        const target = address(id)
        if (!target) return undefined
        const known = state.registered.get(key(target.server, target.uri))
        if (known) return known
        const entry = yield* mcp.getSkill(target).pipe(
          Effect.mapError(
            (error) =>
              new Skill.LoadError({
                skill: id,
                reason: { _tag: "NotConfirmed", server: target.server, uri: target.uri, detail: error.message },
              }),
          ),
        )
        state.confirmed.push(...(yield* accept([{ server: Mcp.ServerName.make(target.server), entry }])))
        yield* skills.reload()
        return state.registered.get(key(target.server, entry.uri))
      })
    const cache = new Map<string, McpClient.SkillFile>()

    const read = (skill: Served, id: Skill.ID, digest: string, file?: Skill.F ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Served {
    pub server: String /* Mcp.ServerName */,
    pub entry: String /* McpClient.Skill */,
    pub name: String,
    pub description: String,
    pub manifest: String,
    pub files: String /* ReadonlyMap<Skill.FilePath, string> */,
    pub version: String,
}
pub type Parsed = String /* | { readonly _tag: "Served" */; // original: type Parsed = | { readonly _tag: "Served"
#[derive(Debug, Clone, PartialEq)]
pub enum Rejection {
    Dynamic,
    NoManifest,
}
impl Rejection {
    pub fn as_str(&self) -> &'static str {
        match self {
            Rejection::Dynamic => "dynamic",
            Rejection::NoManifest => "no_manifest",
        }
    }
}
// Original TypeScript signature (returns Parsed).
pub fn parseEntry(_skill: String /* Mcp.Skill */) {
    // const entry = skill.entry
    //   const rejected = (reason: Rejection): Parsed => ({ _tag: "Rejected", server: skill.server, uri: entry.uri, reason })
    //   if (entry.resources === "dynamic") return rejected("dynamic")
    //   const root = entry.uri.slice(0, entry.uri.lastIndexOf("/") + 1)
    //   const listed = new Map(
    //     entry.resources.flatMap((resource) => {
    //       const file = resource.uri.startsWith(root) ? Skill.parseFilePath(resource.uri.slice(root.length)) : undefined
    //       return file ? [[file, resource.digest] as const] : []
    //     }),
    //   )
    //   const manifest = listed.get(Skill.manifest)
    //   if (!manifest) return rejected("no_manifest")
    //   listed.delete(Skill.manifest)
    //   return {
    //     _tag: "Served",
    //     skill: {
    //       server: skill.server,
    //       entry,
    //       name: entry.frontmatter.name,
    //       description: entry.frontmatter.description,
    //       manifest,
    //       files: listed,
    //       version: `sha256:${Hash.sha256(
    //         [skill.server, entry.uri, ...entry.resources.map((resource) => `${resource.uri} ${resource.digest}`).toSorted()]
    //           .map((part) => `${part.length}:${part}`)
    //           .join(""),
    //       )}`,
    //     },
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Registers the skills connected MCP servers list as `<server>:<name>`, and resolves `<server>:<SKILL.md uri>` to a skill
 * the server confirms through `skills/get` without listing it. Nothing is read until a skill or one of its files is used, and the MCP client checks every file it reads against the listed size and digest. Verified files are
 * kept in memory by server, skill and digest, so a skill whose SKILL.md was loaded once lists its content.
 */
/** A skill a server serves, parsed from its entry. */


 readonly skill: Served }
  | { readonly _tag: "Rejected"; readonly server: Mcp.ServerName; readonly uri: string; readonly reason: Rejection }

/** Why an entry isn't registered: `dynamic` lists no files to check, and a skill needs a listed `SKILL.md`. */
/**
 * Parses one entry a server lists into a skill whose files are known by path and digest. Files outside the skill's
 * folder, or with paths that aren't safe, aren't part of it.
 */


/**
 * Verified files are kept by server, skill and digest, so one server's file is never served for another's. SKILL.md
 * reads are what carry the body without frontmatter.
 */
const cacheKey = (skill: Served, digest: string, file?: Skill.FilePath) =>
  `${skill.server} ${skill.entry.uri} ${file ?? Skill.manifest} ${digest}`

/** The entries that parse, logging the rest once with why. */
const accept = (skills: ReadonlyArray<Mcp.Skill>) =>
  Effect.gen(function* () {
    const parsed = skills.map(parseEntry)
    yield* Effect.forEach(
      parsed.flatMap((item) => (item._tag === "Rejected" ? [item] : [])),
      (item) => Effect.logWarning("skipping MCP skill", { server: item.server, uri: item.uri, reason: item.reason }),
      { discard: true },
    )
    return parsed.flatMap((item) => (item._tag === "Served" ? [item.skill] : []))
  })

/**
 * `<server>:<name>` for each skill. Same-named skills of one server are told apart by the trailing segments of their
 * paths that differ, joined with `.`, which a skill name can't contain: `acme/billing/refunds` and
 * `acme/support/refunds` become `docs:billing.refunds` and `docs:support.refunds`. Paths that never differ, such as
 * one skill under two URI schemes, also get a hash of the URI.
 */
function ids(listed: ReadonlyArray<Served>) {
  return Array.from(Map.groupBy(listed, (skill) => `${skill.server}:${skill.name}`)).flatMap(([id, group]) => {
    if (group.length === 1) return group.map((skill) => ({ skill, id: Skill.ID.make(id) }))
    const segments = group.map((skill) => path(skill.entry.uri))
    const longest = Math.max(...segments.map((parts) => parts.length))
    const labels =
      Array.from({ length: longest - 1 }, (_, index) =>
        segments.map((parts) => parts.slice(-(index + 2)).join(".")),
      ).find((candidate) => new Set(candidate).size === candidate.length) ??
      group.map((skill, index) => `${segments[index]?.join(".")}.${Hash.sha256(skill.entry.uri).slice(0, 8)}`)
    return group.map((skill, index) => ({ skill, id: Skill.ID.make(`${skill.server}:${labels[index]}`) }))
  })
}

const path = (uri: string) =>
  uri
    .replace(/^[A-Za-z][A-Za-z0-9+.-]*:\/\//, "")
    .replace(/\/SKILL\.md$/, "")
    .split("/")

/** A skill addressed as `<server>:<SKILL.md uri>`, as in `docs:skill://acme/billing/refunds/SKILL.md`. */
function address(value: string) {
  const colon = value.indexOf(":")
  if (colon <= 0) return undefined
  const uri = value.slice(colon + 1)
  if (!uri.endsWith("/SKILL.md") || !/^[A-Za-z][A-Za-z0-9+.-]*:./.test(uri)) return undefined
  return { server: value.slice(0, colon), uri }
}"#;

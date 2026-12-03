//! Rust counterpart of the TypeScript module `romacode/packages/core/src/repository.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "path"
//   import { fileURLToPath } from "url"
//   import { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type RemoteReference = String /* BaseReference & {
  readonly protocol?: string
} */; // original: type RemoteReference = BaseReference & {
  readonly protocol?: string
}
pub type FileReference = String /* BaseReference & {
  readonly host: "file"
  readonly protocol: "file:"
} */; // original: type FileReference = BaseReference & {
  readonly host: "file"
  readonly protocol: "file:"
}
pub type Reference = String /* RemoteReference | FileReference */; // original: type Reference = RemoteReference | FileReference
#[derive(Debug, Clone, Default)]
pub struct InvalidReferenceError {
}

impl InvalidReferenceError {
}
#[derive(Debug, Clone, Default)]
pub struct UnsupportedLocalRepositoryError {
}

impl UnsupportedLocalRepositoryError {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidBranchError {
}

impl InvalidBranchError {
}
// Original TypeScript signature (returns Reference | undefined).
pub fn parse(_input: String) {
    // const cleaned = normalizeInput(input)
    //   if (!cleaned) return
    //
    //   const githubPrefixed = cleaned.match(/^github:([^/\s]+)\/([^/\s]+)$/)
    //   if (githubPrefixed) return buildRemote({ host: "github.com", segments: [githubPrefixed[1], githubPrefixed[2]] })
    //
    //   if (!cleaned.includes("://")) {
    //     const scp = cleaned.match(/^(?:[^@/\s]+@)?([^:/\s]+):(.+)$/)
    //     if (scp) return buildRemote({ host: scp[1], segments: parts(scp[2]), remote: cleaned })
    //
    //     const direct = parts(cleaned)
    //     if (direct.length >= 2 && hostLike(direct[0])) return buildRemote({ host: direct[0], segments: direct.slice(1) })
    //     if (direct.length === 2) return buildRemote({ host: "github.com", segments: direct })
    //   }
    //
    //   try {
    //     const url = new URL(cleaned)
    //     if (url.protocol === "file:") return buildFile({ url, remote: cleaned })
    //     const segments = parts(url.pathname)
    //     return buildRemote({
    //       host: url.host,
    //       segments,
    //       remote: url.host === "github.com" ? githubRemote(segments.join("/")) : cleaned,
    //       protocol: url.protocol,
    //     })
    //   } catch {
    //     return
    //   }
}
// Original TypeScript signature (returns RemoteReference).
pub fn parseRemote(_input: String) {
    // const reference = parse(input)
    //   if (!reference) {
    //     throw new InvalidReferenceError({
    //       repository: input,
    //       message: "Repository must be a git URL, host/path reference, or GitHub owner/repo shorthand",
    //     })
    //   }
    //   if (!isRemote(reference)) {
    //     throw new UnsupportedLocalRepositoryError({
    //       repository: input,
    //       message: "Local file repositories are not supported",
    //     })
    //   }
    //   return reference
}
pub fn validateBranch(_branch: String) {
    // if (/^[A-Za-z0-9/_.-]+$/.test(branch) && !branch.startsWith("-") && !branch.includes("..")) return
    //   throw new InvalidBranchError({
    //     branch,
    //     message: "Branch must contain only alphanumeric characters, /, _, ., and -, and cannot start with - or contain ..",
    //   })
}
// Original TypeScript signature (returns reference is FileReference).
pub fn isFile(_reference: Reference) {
    // return reference.protocol === "file:"
}
// Original TypeScript signature (returns reference is RemoteReference).
pub fn isRemote(_reference: Reference) {
    // return !isFile(reference)
}
// Original TypeScript signature (returns string).
pub fn cachePath(_root: String, _reference: Reference, _branch: String) {
    // const base = path.join(root, ...reference.host.split(":"), ...reference.segments)
    //   return branch ? `${base}@${encodeURIComponent(branch)}` : base
}
// Original TypeScript signature (returns string).
pub fn cacheIdentity(_reference: Reference) {
    // return `${reference.host}/${reference.path}`
}
// Original TypeScript signature (returns boolean).
pub fn same(_left: Reference, _right: Reference) {
    // return cacheIdentity(left) === cacheIdentity(right)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type BaseReference = {
  readonly host: string
  readonly path: string
  readonly segments: string[]
  readonly repo: string
  readonly remote: string
  readonly label: string
}

,
) {}

,
) {}

) {}











/**
 * Checkouts are keyed by remote and branch: a branch-specific reference gets
 * its own directory so branchless refreshes can never move it. The branch is
 * percent-encoded because valid branch names may contain `/`.
 */






function normalizeInput(input: string) {
  return input
    .trim()
    .replace(/^git\+/, "")
    .replace(/#.*$/, "")
    .replace(/\/+$/, "")
}

function trimGitSuffix(input: string) {
  return input.replace(/\.git$/, "")
}

function parts(input: string) {
  return input
    .split("/")
    .map((item) => trimGitSuffix(item.trim()))
    .filter(Boolean)
}

// cachePath makes each `:`-separated host part a directory.
function safeHost(input: string) {
  return Boolean(input) && !input.startsWith("-") && input.split(":").every(safeSegment)
}

function safeSegment(input: string) {
  return input !== "." && input !== ".." && !input.includes(":") && !/[\s/\\]/.test(input)
}

function hostLike(input: string) {
  return input.includes(".") || input.includes(":") || input === "localhost"
}

function withSlash(input: string) {
  return input.endsWith("/") ? input : `${input}/`
}

function githubRemote(pathname: string) {
  const base = process.env.ROMACODE_REPO_CLONE_GITHUB_BASE_URL
  if (!base) return `https://github.com/${pathname}.git`
  return new URL(`${pathname}.git`, withSlash(base)).href
}

function buildRemote(input: { host: string; segments: string[]; remote?: string; protocol?: string }) {
  const segments = input.segments.map(trimGitSuffix).filter(Boolean)
  if (!safeHost(input.host) || !segments.length || segments.some((segment) => !safeSegment(segment))) return
  const repositoryPath = segments.join("/")
  const host = input.host.toLowerCase()
  return {
    host,
    path: repositoryPath,
    segments,
    repo: segments[segments.length - 1],
    remote:
      input.remote ?? (host === "github.com" ? githubRemote(repositoryPath) : `https://${host}/${repositoryPath}.git`),
    label: host === "github.com" && segments.length === 2 ? repositoryPath : `${host}/${repositoryPath}`,
    protocol: input.protocol,
  } satisfies RemoteReference
}

function buildFile(input: { url: URL; remote: string }) {
  const filePath = path.normalize(fileURLToPath(input.url))
  const segments = filePath.split(/[\\/]+/).filter(Boolean)
  if (!segments.length) return
  return {
    host: "file",
    path: filePath,
    segments: segments.map((segment) => segment.replace(/:$/, "")),
    repo: trimGitSuffix(segments[segments.length - 1]),
    remote: input.remote,
    label: filePath,
    protocol: "file:",
  } satisfies FileReference
}"#;

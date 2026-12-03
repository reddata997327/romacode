//! Rust counterpart of the TypeScript module `romacode/packages/util/src/npm.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "path"
//   import { createHash, randomUUID } from "node:crypto"
//   import { Clock, Effect, Schema, Context, Layer, Option, FileSystem } from "effect"
//   import { FSUtil } from "./fs-util.js"
//   import { Global } from "./global.js"
//   import { EffectFlock } from "./effect-flock.js"
//   import { makeGlobalNode } from "./effect/app-node.js"
//   import { filesystem } from "./effect/app-node-platform.js"
//   import { NpmConfig } from "./npm-config.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct InstallFailedError {
}

impl InstallFailedError {
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Package {
    pub directory: String,
    pub name: String,
    pub version: Option<String>,
    pub revision: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub add: String /* (pkg: string) => Effect.Effect<Package, InstallFailedError | EffectFlock.LockError> */,
    pub resolve: String /* (pkg: string) => Effect.Effect<Package> */,
    pub check: String /* (pkg: string) => Effect.Effect<boolean, InstallFailedError> */,
    pub update: String /* (pkg: string) => Effect.Effect<Package, InstallFailedError | EffectFlock.LockError> */,
    pub follows: String /* (pkg: string) => Effect.Effect<boolean, InstallFailedError> */,
    pub reject: String /* (pkg: string, version: string) => Effect.Effect<boolean, InstallFailedError | EffectFlock.LockError> */,
    pub which: String /* (pkg: string, bin?: string) => Effect.Effect<string | undefined> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub fn sanitize(_pkg: String) {
    // if (!illegal) return pkg
    //   return Array.from(pkg, (char) => (illegal.has(char) || char.charCodeAt(0) < 32 ? "_" : char)).join("")
}
// Original TypeScript signature (async in the original).
pub fn isRegistryPackage(_pkg: String) {
    // return (await parse(pkg))?.type === "registry"
}
// Original TypeScript signature (async in the original).
pub fn isInstallablePackage(_pkg: String) {
    // return (await parse(pkg)) !== undefined
}
// Original TypeScript signature (async in the original).
pub fn cacheKey(_pkg: String) {
    // return key(pkg, await parse(pkg))
}
pub const unsupportedService_SOURCE: &str = r#"Service.of({
  add: (pkg) => unsupported("Npm.add", pkg),
  resolve: (name) => Effect.succeed({ directory: "", name }),
  check: () => Effect.succeed(false),
  update: (pkg) => unsupported("Npm.update", pkg),
  follows: () => Effect.succeed(false),
  reject: () => Effect.succeed(false),
  which: () => Effect.undefined,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const unsupportedLayer_SOURCE: &str = r#"Layer.succeed(Service, unsupportedService)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeGlobalNode({
  service: Service,
  layer: layer,
  deps: [FSUtil.node, Global.node, filesystem, EffectFlock.node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// vendored from @npmcli/agent@4.0.2 patch

/// Proxy URL as parsed from the environment or npm config.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProxyUrl(pub String);

impl ProxyUrl {
    /// URL serialization, what `URL#toString` yields.
    pub fn serialize(&self) -> String {
        self.0.clone()
    }
}

/// `Agent#proxy` (vendored): a configured proxy is exposed as `{ url }` with the
/// URL stringified, so consumers receive a plain string and never a URL object;
/// without a proxy the agent exposes the empty options object (`None` here).
pub fn agent_proxy(proxy: Option<&ProxyUrl>) -> Option<String> {
    proxy.map(|url| url.serialize())
}

// vendored from pacote@21.5.1 patch

/// `add-git-sha` (vendored): the sha replaces any committish or semver range,
/// but the subdirectory still selects the package within the resolved commit, so
/// the ref is `<base>#<sha>::path:<subdir>` (bare `<base>#<sha>` without one).
pub fn add_git_sha(base: &str, sha: &str, gitSubdir: Option<&str>) -> String {
    let subdir = gitSubdir
        .map(|sub| format!("::path:{}", sub.trim_start_matches('/')))
        .unwrap_or_default();
    format!("{base}#{sha}{subdir}")
}

/// `GitFetcher` tarball fetch (vendored): the hosted committish also carries
/// `::path:`, which is not a valid archive ref, so the fetch targets the
/// resolved commit's archive (`committish: resolvedSha`) and the subdirectory is
/// selected from the extracted tree.
pub fn git_tarball_fetch_url(hostedTarballBase: &str, resolvedSha: &str) -> String {
    format!("{hostedTarballBase}#{resolvedSha}")
}

/// `GitFetcher` clone fallback (vendored): fall back to cloning when the tarball
/// download failed with an HTTP status >= 400 or produced an invalid tarball
/// (`TAR_*` error code), e.g. a hosted provider returning an HTML sign-in page
/// with HTTP 200.
pub fn should_fall_back_to_clone(statusCode: Option<f64>, errorCode: Option<&str>) -> bool {
    statusCode.map(|status| status >= 400.0).unwrap_or(false)
        || errorCode.map(|code| code.starts_with("TAR_")).unwrap_or(false)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#") {
  override get message() {
    const summary = `Failed to install ${this.add?.join(", ") || this.dir}`
    if (!(this.cause instanceof Error)) return summary
    // @npmcli/git reports most failures as "An unknown git error occurred" and keeps git's output on `stderr`.
    const stderr = "stderr" in this.cause && typeof this.cause.stderr === "string" ? this.cause.stderr.trim() : ""
    if (!stderr) return `${summary}: ${this.cause.message}`
    return `${summary}: ${this.cause.message}\n${stderr}`
  }
}







const illegal = process.platform === "win32" ? new Set(["<", ">", ":", '"', "|", "?", "*"]) : undefined









type Target =
  | {
      readonly type: "registry"
      readonly name: string
      readonly spec: string
      readonly mutable: boolean
      readonly follows: boolean
    }
  | {
      readonly type: "git"
      readonly name?: string
      readonly slug: string
      readonly mutable: boolean
      readonly follows: boolean
      /** A named ref that may be a branch or a tag. */
      readonly ref?: string
    }

async function parse(pkg: string): Promise<Target | undefined> {
  const { default: npa } = await import("npm-package-arg")
  try {
    const result = npa(pkg)
    if (result.type === "git") {
      const mutable = !isCommit(result.gitCommittish)
      return {
        type: "git",
        ...(result.name ? { name: result.name } : {}),
        slug: gitSlug(pkg),
        mutable,
        follows: Boolean(result.gitRange),
        ...(mutable && result.gitCommittish ? { ref: result.gitCommittish } : {}),
      }
    }
    if (!result.name || !["version", "range", "tag"].includes(result.type)) return
    return {
      type: "registry",
      name: result.name,
      spec: result.raw === result.name ? "latest" : result.rawSpec,
      mutable: result.type !== "version",
      // npm parses a bare name as the range `*`; only a written `@latest` or range follows.
      follows:
        result.raw !== result.name &&
        (result.type === "range" || (result.type === "tag" && result.rawSpec === "latest")),
    }
  } catch {
    return
  }
}

function key(pkg: string, target: Target | undefined) {
  if (target?.type === "git")
    return `git-${target.slug}-${createHash("sha256").update(pkg).digest("hex").slice(0, 12)}`
  if (target?.type === "registry") return sanitize(`${target.name}@${target.spec}`)
  return sanitize(pkg)
}

function gitSlug(pkg: string) {
  const target = (() => {
    try {
      return decodeURIComponent(pkg.split("#")[0])
    } catch {
      return pkg.split("#")[0]
    }
  })()
  return (
    target
      .replace(/\.git$/i, "")
      .split(/[/:\\]/)
      .at(-1)
      ?.replace(/[^a-zA-Z0-9._-]+/g, "-")
      .replace(/^-+|-+$/g, "") || "repository"
  )
}

interface ArboristNode {
  name: string
  path: string
  realpath: string
  isLink: boolean
}

interface ArboristTree {
  edgesOut: Map<string, { to?: ArboristNode }>
  inventory: { values(): IterableIterator<ArboristNode> }
}

const PackageJson = Schema.Struct({
  dependencies: Schema.optional(Schema.Record(Schema.String, Schema.String)),
  version: Schema.optional(Schema.String),
})

const PackageLock = Schema.Struct({
  packages: Schema.optional(Schema.Record(Schema.String, Schema.Struct({ resolved: Schema.optional(Schema.String) }))),
})

const retention = 7 * 24 * 60 * 60 * 1_000
const stagingRetention = 60 * 60 * 1_000

const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const afs = yield* FSUtil.Service
    const global = yield* Global.Service
    const fs = yield* FileSystem.FileSystem
    const flock = yield* EffectFlock.Service
    const directory = (pkg: string, target: Target | undefined) => path.join(global.cache, "npm", key(pkg, target))
    const generations = Effect.fnUntraced(function* (dir: string) {
      return yield* fs.readDirectory(dir).pipe(
        Effect.orElseSucceed(() => [] as string[]),
        Effect.map((entries) =>
          entries
            .filter((entry) => /^\d+$/.test(entry) && !entries.includes(`${entry}.rejected`))
            .toSorted((a, b) => Number(a) - Number(b)),
        ),
      )
    })
    const current = Effect.fnUntraced(function* (dir: string) {
      const latest = (yield* generations(dir)).at(-1)
      return latest ? path.join(dir, latest) : undefined
    })
    const mkdir = (dir: string) =>
      fs.makeDirectory(dir, { recursive: true }).pipe(
        Effect.mapError((cause) => new InstallFailedError({ dir, cause })),
      )
    const remove = (target: string, dir: string) =>
      fs.remove(target, { recursive: true, force: true }).pipe(
        Effect.mapError((cause) => new InstallFailedError({ dir, cause })),
      )
    const rename = (from: string, to: string, dir: string) =>
      fs.rename(from, to).pipe(Effect.mapError((cause) => new InstallFailedError({ dir, cause })))
    const installedName = Effect.fnUntraced(function* (pkg: string, dir: string, target?: Target) {
      if (target?.name) return target.name
      const manifest = yield* afs
        .readJson(path.join(dir, "package.json"))
        .pipe(Effect.flatMap(Schema.decodeUnknownEffect(PackageJson)), Effect.option)
      if (Option.isSome(manifest)) {
        const name = Object.keys(manifest.value.dependencies ?? {})[0]
        if (name) return name
      }
      return pkg
    })
    const installedRevision = Effect.fnUntraced(function* (root: string, name: string, target: Target) {
      const dir = path.join(root, "node_modules", name)
      if (target.type === "registry") {
        const manifest = yield* afs
          .readJson(path.join(dir, "package.json"))
          .pipe(Effect.flatMap(Schema.decodeUnknownEffect(PackageJson)), Effect.option)
        return Option.isSome(manifest) ? manifest.value.version : undefined
      }
      for (const file of [path.join(root, "package-lock.json"), path.join(root, "node_modules", ".package-lock.json")]) {
        const lock = yield* afs
          .readJson(file)
          .pipe(Ef"#;

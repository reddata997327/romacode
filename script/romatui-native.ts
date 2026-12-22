// Ensures the vendored RomaTui native library for this host is in place before
// cargo runs. `bun run cargo` (package.json) calls this with `--quiet` ahead of
// every cargo invocation; `bun run romatui:native` is the explicit form.
//
// The workspace pins `romatui` to a git rev whose branch vendors the linux-x64
// native library (`packages/native/lib/<platform>` inside the checkout), so a
// plain build links it with no release zip or ROMATUI_LIB_DIR. What this hook
// adds:
//
// * when the pinned checkout's vendored library is missing for this host (a
//   fresh clone on another platform, a pruned checkout), the matching release
//   archive `romatui-native-v<version>-<release>.zip` is fetched from the
//   pinned repository's releases and its platform directory is installed into
//   the checkout, verified against the library table below (the same table
//   `romatui-sys/build.rs` resolves with);
// * when `ROMATUI_LIB_DIR` is set, the operator has already decided: nothing
//   happens;
// * when no checkout exists yet, cargo will fetch the dep itself and the next
//   invocation sees it, so this exits 0 without touching anything.
//
// No output in the normal path with `--quiet`; a short line otherwise.

import path from "node:path"
import process from "node:process"
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { spawnSync } from "node:child_process"

// The library table, mirrored from `romatui-sys/build.rs`: each Rust target,
// its artifact directory under `packages/native/lib`, its shared library, and
// its release archive's platform name.
const TARGETS: Array<[string, string, string, string]> = [
  ["x86_64-unknown-linux-gnu", "x86_64-linux", "libromatui.so", "linux-x64"],
  ["aarch64-unknown-linux-gnu", "aarch64-linux", "libromatui.so", "linux-arm64"],
  ["x86_64-unknown-linux-musl", "x86_64-linux-musl", "libromatui.so", "linux-x64-musl"],
  ["aarch64-unknown-linux-musl", "aarch64-linux-musl", "libromatui.so", "linux-arm64-musl"],
  ["aarch64-apple-darwin", "aarch64-macos", "libromatui.dylib", "darwin-arm64"],
  ["x86_64-apple-darwin", "x86_64-macos", "libromatui.dylib", "darwin-x64"],
  ["x86_64-pc-windows-msvc", "x86_64-windows", "romatui.dll", "windows-x64"],
  ["x86_64-pc-windows-gnu", "x86_64-windows", "romatui.dll", "windows-x64"],
  ["aarch64-pc-windows-msvc", "aarch64-windows", "romatui.dll", "windows-arm64"],
  ["aarch64-pc-windows-gnullvm", "aarch64-windows", "romatui.dll", "windows-arm64"],
]

const usage = "Usage: bun run script/romatui-native.ts [--quiet] [version]"

const args = process.argv.slice(2)
const quiet = args.includes("--quiet") || process.env.ROMATUI_NATIVE_QUIET === "1"
const unknown = args.find((a) => a.startsWith("-") && a !== "--quiet")
if (unknown) {
  console.error(`Unknown option: ${unknown}`)
  console.error(usage)
  process.exit(1)
}
const versionArg = args.find((a) => a !== "--quiet" && !a.startsWith("-"))

const root = path.resolve(import.meta.dir, "..")

function cargoHome(): string {
  return process.env.CARGO_HOME || path.join(process.env.HOME || process.env.USERPROFILE || "", ".cargo")
}

// The pinned rev and repository, read from the workspace's Cargo.toml.
function pinned(): { rev: string; repo: string; version?: string } | null {
  const manifest = path.join(root, "Cargo.toml")
  if (!existsSync(manifest)) return null
  const text = readFileSync(manifest, "utf8")
  const romatui = text.split("\n").find((line) => line.trimStart().startsWith("romatui ="))
  if (!romatui) return null
  const rev = /rev\s*=\s*"([0-9a-f]{6,40})"/.exec(romatui)?.[1]
  const repo = /git\s*=\s*"([^"]+)"/.exec(romatui)?.[1]
  if (!rev || !repo) return null
  return { rev, repo, version: /romatui-v(\d+\.\d+\.\d+)/.exec(repo)?.[1] }
}

// The checkout cargo has on disk for the pinned rev, if it exists.
function checkoutFor(rev: string): string | null {
  const base = path.join(cargoHome(), "git", "checkouts")
  if (!existsSync(base)) return null
  const short = rev.slice(0, 6)
  for (const dir of readdirSync(base)) {
    if (!dir.startsWith("romatui-")) continue
    const entries = readdirSync(path.join(base, dir))
    const hit = entries.find((entry) => entry.startsWith(short))
    if (hit && existsSync(path.join(base, dir, hit, "packages", "native"))) {
      return path.join(base, dir, hit)
    }
  }
  return null
}

// The host's Rust target triple, from `rustc -vV` (rustc is on PATH ahead of
// the cargo run this hook fronts).
function hostTarget(): string | null {
  const probe = spawnSync("rustc", ["-vV"], { encoding: "utf8" })
  if (probe.status !== 0) return null
  const line = (probe.stdout as string).split("\n").find((line) => line.startsWith("host:"))
  return line?.slice("host:".length).trim() || null
}

const FNV_OFFSET = 0xcbf2_9ce4_8422_2325n
const FNV_PRIME = 0x0100_0000_01b3n
const U64_MASK = 0xffff_ffff_ffff_ffffn

// fnv1a64, the hash romatui-sys's generated.rs records for the header, so the
// installed library can be checked against the pinned ABI without a build.
// Rust's u64 wraps on multiply; the mask keeps the BigInt arithmetic in range.
function fnv1a64(bytes: Uint8Array): string {
  let hash = FNV_OFFSET
  for (const byte of bytes) {
    hash = ((hash ^ BigInt(byte)) * FNV_PRIME) & U64_MASK
  }
  return hash.toString(16).padStart(16, "0")
}

function recordedHeaderHash(checkout: string): string | null {
  const generated = path.join(checkout, "packages", "rust", "crates", "romatui-sys", "src", "generated.rs")
  if (!existsSync(generated)) return null
  const text = readFileSync(generated, "utf8")
  const prefix = "pub const ROMATUI_HEADER_FNV1A64: u64 = 0x"
  const line = text.split("\n").find((line) => line.startsWith(prefix))
  if (!line) return null
  // `0x95c1_4bf8_2763_459a;` — the underscores are Rust's digit grouping, out
  // first, then the trailing semicolon
  return line.slice(prefix.length).replace(/[_;\s]/g, "") || null
}

async function installFromRelease(repo: string, version: string, release: string, into: string): Promise<boolean> {
  const url = `${repo.replace(/\.git$/, "")}/releases/download/v${version}/romatui-native-v${version}-${release}.zip`
  let response: Response
  try {
    response = await fetch(url)
  } catch (error) {
    console.error(`[romatui-native] fetch failed: ${url}: ${error}`)
    return false
  }
  if (!response.ok) {
    console.error(`[romatui-native] ${url} answered HTTP ${response.status}`)
    return false
  }
  const bytes = new Uint8Array(await response.arrayBuffer())
  const work = mkdtempSync(path.join(tmpdir(), "romatui-native-"))
  const zip = path.join(work, "release.zip")
  writeFileSync(zip, bytes)
  const run = spawnSync("unzip", ["-o", zip, "-d", work], { encoding: "utf8" })
  if (run.status !== 0) {
    console.error(`[romatui-native] unzip failed: ${run.stderr || run.stdout}`)
    rmSync(work, { recursive: true, force: true })
    return false
  }
  // The archive carries the platform directory (packages/native/lib/<release>/
  // or <release>/ depending on how it was packed); find the library in it.
  const wanted = TARGETS.find(([, , , name]) => name === release)
  if (!wanted) return false
  const flat = path.join(work, release, wanted[2])
  const nested = path.join(work, "packages", "native", "lib", release, wanted[2])
  const source = existsSync(flat)
    ? path.join(work, release)
    : existsSync(nested)
      ? path.join(work, "packages", "native", "lib", release)
      : null
  if (!source) {
    console.error(`[romatui-native] the archive does not carry ${wanted[2]}`)
    rmSync(work, { recursive: true, force: true })
    return false
  }
  mkdirSync(into, { recursive: true })
  for (const file of readdirSync(source)) {
    writeFileSync(path.join(into, file), readFileSync(path.join(source, file)))
  }
  rmSync(work, { recursive: true, force: true })
  return true
}

function versionFromCheckout(checkout: string): string | undefined {
  const pkg = path.join(checkout, "packages", "native", "package.json")
  if (!existsSync(pkg)) return undefined
  try {
    return JSON.parse(readFileSync(pkg, "utf8")).version
  } catch {
    return undefined
  }
}

async function main(): Promise<number> {
  const pinnedRev = pinned()
  if (!pinnedRev) {
    if (!quiet) console.log("[romatui-native] no romatui pin in Cargo.toml: nothing to do")
    return 0
  }
  if (process.env.ROMATUI_LIB_DIR) {
    if (!quiet) console.log("[romatui-native] ROMATUI_LIB_DIR is set: nothing to do")
    return 0
  }
  const checkout = checkoutFor(pinnedRev.rev)
  if (!checkout) {
    if (!quiet) console.log("[romatui-native] the pinned checkout is not on disk yet: cargo fetches it")
    return 0
  }
  const target = hostTarget()
  if (!target) {
    if (!quiet) console.log("[romatui-native] no rustc on PATH: nothing to check")
    return 0
  }
  const entry = TARGETS.find(([name]) => name === target)
  if (!entry) {
    if (!quiet) console.log(`[romatui-native] ${target} is not in the library table: nothing to do`)
    return 0
  }
  const [, platform, sharedLibrary, release] = entry
  const libDir = path.join(checkout, "packages", "native", "lib", platform)
  const staticArchive = path.join(libDir, "libromatui.a")
  const shared = path.join(libDir, sharedLibrary)
  const header = path.join(libDir, "romatui.h")
  const present = existsSync(staticArchive) || existsSync(shared)
  if (present && existsSync(header)) {
    const recorded = recordedHeaderHash(checkout)
    if (!recorded) return 0
    const actual = fnv1a64(readFileSync(header))
    if (actual === recorded) return 0
    if (!quiet) {
      console.log(`[romatui-native] the vendored header does not match the pinned ABI (${actual} != ${recorded})`)
    }
  } else if (!quiet) {
    console.log(`[romatui-native] no vendored native library for ${platform} in the pinned checkout`)
  }
  const version = versionArg || pinnedRev.version || versionFromCheckout(checkout)
  if (!version) {
    console.error("[romatui-native] cannot tell which release to install: pass the version, e.g. 0.9.12")
    return 1
  }
  if (!quiet) {
    console.log(`[romatui-native] installing romatui-native-v${version}-${release}.zip from the pinned repository`)
  }
  const ok = await installFromRelease(pinnedRev.repo, version, release, libDir)
  if (!ok) {
    console.error(
      `[romatui-native] the native library for ${platform} is not in place: extract ` +
        `romatui-native-v${version}-${release}.zip from RomaTui's v${version} release and set ROMATUI_LIB_DIR to that directory`,
    )
    return 1
  }
  if (!quiet) console.log(`[romatui-native] installed into ${path.relative(root, libDir)}`)
  return 0
}

process.exit(await main())

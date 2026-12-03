//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/script/romatui-native.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createHash } from "node:crypto"
//   import { mkdir, rename, rm } from "node:fs/promises"
//   import { homedir } from "node:os"
//   import path from "node:path"
//   import { unzip } from "./zip"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Installs RomaTui's native library for the client's pin from the RomaTui release zip: the header, the static archive
// romatui-sys links, and every licence and source-notice file of the zip (under `licenses/`). The zip is checked
// against the sha256 in `releases` below and its `romatui.h` against the release's header hash, which romatui-sys's
// build script checks again against its bindings. The release zips carry no GitHub attestation, so this table is the
// control: a re-pin adds the release's rows from `gh release view <tag> -R reddata997327/romatui --json assets`.
//
// Usage: bun run script/romatui-native.ts [--target <rust-target>] [--dest <dir>] [--quiet]
//   The tag is `v` and the exact crates.io version of the `romatui` dependency in Cargo.toml
//   (`version = "=X.Y.Z"`). Without `--target` it installs the
//   host's library into the directory `.cargo/config.toml` names (`.romatui/<tag>/host`); with `--target` into
//   `.romatui/<tag>/<target>`, unless `--dest` names another. It prints the directory, for `ROMATUI_LIB_DIR`.
//   Downloaded zips are kept in `$XDG_CACHE_HOME/romacode/romatui-native`, so a new worktree needs no network.
//   `--quiet` is the check `bun run cargo` runs first: silent when the directory is current, when `ROMATUI_LIB_DIR`
//   is set in the shell, or when the pin is no release (a `git` or `path` spec, which brings its own directory).
//
// Needs only Bun: the zip is read here, so it runs the same on Linux, macOS and Windows.





// The RomaTui releases the client can pin: the commit the tag names, the FNV-1a 64 of its `romatui.h`, and the sha256
// of `romatui-native-<tag>-<platform>.zip` for each platform.
const releases: Record<string, { commit: string; header: string; zips: Record<string, string> }> = {
  "v0.9.12": {
    commit: "00c3a441dd50ce33660f73e7515cfabe744bdb0b",
    header: "0x95c14bf82763459a",
    zips: {
      "darwin-arm64": "edd74da3bc85d7a69fbce751458a8e87d56caf93d267a61c21c0b91971e4fb63",
      "darwin-x64": "dabbf9994cd6099a4df500f0f97385768e1f305fc14c4e5d03165f5a8c841f92",
      "linux-arm64": "a2765ad86d2b156b83a3aed2bce50efb1a6900684db458be94e4f22b0eb4ab3e",
      "linux-arm64-musl": "4592708cac5ed383aff96ff8aba3e19f16f8589a1a7f785968e3cc1faa894c60",
      "linux-x64": "30758b5c7e99a2c3ba8d2f2fb5f83887bc367970e0cf1266cc1def28b523b5f7",
      "linux-x64-musl": "82ba8a7605b517208439006de8eaa0310bf7ad6a6e590c70cf91ad24480a0823",
      "windows-arm64": "09046e11def99a81507bc0607ca6b85414adadc531f5bc3f94332cd6089ed5a3",
      "windows-x64": "2fae711f9dd14db01fc1a34b87b9473e8547b0c3b6d305e0f3d3f1a268a5146f",
    },
  },
}

// Each Rust target, its zip's platform, and the static archive romatui-sys links with its default `static` feature.
const targets: Record<string, { platform: string; archive: string }> = {
  "x86_64-unknown-linux-gnu": { platform: "linux-x64", archive: "libromatui.a" },
  "aarch64-unknown-linux-gnu": { platform: "linux-arm64", archive: "libromatui.a" },
  "x86_64-unknown-linux-musl": { platform: "linux-x64-musl", archive: "libromatui.a" },
  "aarch64-unknown-linux-musl": { platform: "linux-arm64-musl", archive: "libromatui.a" },
  "x86_64-apple-darwin": { platform: "darwin-x64", archive: "libromatui.a" },
  "aarch64-apple-darwin": { platform: "darwin-arm64", archive: "libromatui.a" },
  "x86_64-pc-windows-msvc": { platform: "windows-x64", archive: "romatui-static.lib" },
  "aarch64-pc-windows-msvc": { platform: "windows-arm64", archive: "romatui-static.lib" },
}

const root = path.resolve(import.meta.dir, "..")
const args = process.argv.slice(2)
const quiet = args.includes("--quiet")
const option = (name: string) => (args.includes(name) ? args[args.indexOf(name) + 1] : undefined)

if (quiet && process.env.ROMATUI_LIB_DIR) process.exit(0)
const dependency = (await Bun.file(path.join(root, "Cargo.toml")).text()).match(/^romatui = \{[^}]*\}/m)?.[0] ?? ""
const version = /\b(git|path) = /.test(dependency) ? undefined : dependency.match(/\bversion = "=([^"]+)"/)?.[1]
if (!version && quiet) process.exit(0)
const tag = `v${must(
  version,
  "the romatui dependency in Cargo.toml pins no crates.io release (`version = \"=X.Y.Z\"`); build the library for its rev or path",
)}`
const release = must(releases[tag], `no sha256 table for ${tag}; add its rows to script/romatui-native.ts`)
const target = option("--target") ?? host()
const spec = must(targets[target], `no RomaTui release zip for ${target}; it has ${Object.keys(targets).join(", ")}`)
const dest = path.resolve(
  option("--dest") ?? (option("--target") ? path.join(root, ".romatui", tag, target) : await configured()),
)
const zip = `romatui-native-${tag}-${spec.platform}.zip`
const sha256 = release.zips[spec.platform]

if (!(await current())) await install()
if (!quiet) console.log(dest)

/** Whether `dest` holds this release's files for the target: its STAMP names them and the header still hashes right. */
async function current() {
  const stamp = Bun.file(path.join(dest, "STAMP.json"))
  if (!(await stamp.exists())) return false
  const known = await stamp.json()
  if (known.tag !== tag || known.target !== target || known.sha256 !== sha256) return false
  if (!(await Bun.file(path.join(dest, spec.archive)).exists())) return false
  return fnv1a64(await Bun.file(path.join(dest, "romatui.h")).bytes()) === release.header
}

async function install() {
  const bytes = await download()
  const files = unzip(bytes, zip, fail)
  const header = files.get("romatui.h")
  if (!header || fnv1a64(header) !== release.header) fail(`${zip}'s romatui.h does not hash to ${release.header}`)
  if (!files.has(spec.archive)) fail(`${zip} has no ${spec.archive}`)
  const notices = [...files.keys()].filter((name) =>
    /^(LICENSE|COPYING|NOTICE|AUTHORS|PATENTS)|-SOURCE\.md$/.test(name),
  )
  if (!notices.includes("LICENSE")) fail(`${zip} has no LICENSE (RomaTui's own)`)
  // Written beside `dest` and renamed into place, so a build never sees half a directory.
  const staged = `${de"#;

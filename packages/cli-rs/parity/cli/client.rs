//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/cli/client.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { mkdir, mkdtemp } from "node:fs/promises"
//   import path from "node:path"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum Side {
    Ts,
    Rs,
}
impl Side {
    pub fn as_str(&self) -> &'static str {
        match self {
            Side::Ts => "ts",
            Side::Rs => "rs",
        }
    }
}
// Original TypeScript signature (returns [Side, Side]).
pub fn parseSides(_value: String) {
    // const sides = (value ?? "ts,rs").split(",")
    //   if (sides.length !== 2 || !sides.every((side): side is Side => side === "ts" || side === "rs"))
    //     throw new Error(`--sides takes two of ts and rs, for example ts,rs (got ${value})`)
    //   return [sides[0], sides[1]]
}
pub fn command(_side: Side, _args: Vec<String>) {
    // if (side === "ts")
    //     return [
    //       "bun",
    //       "--no-install",
    //       `--preload=${Bun.resolveSync("@romatui/solid/preload", cli)}`,
    //       path.join(cli, "src/index.ts"),
    //       ...args,
    //     ]
    //   return [process.env.ROMACODE_RS_BIN ?? path.join(rs, "target/debug/romacode-native"), ...args]
}
// Original TypeScript signature (async in the original).
pub fn buildRust(_sides: Vec<Side>) {
    // if (!sides.includes("rs") || process.env.ROMACODE_RS_BIN) return
    //   // The package script `cargo` runs first: RomaTui's native library for the pin, when it is missing.
    //   const proc = Bun.spawn(["bun", "run", "--silent", "cargo", "build", "--quiet", "-p", "romacode-cli", "--bins"], {
    //     cwd: rs,
    //     stdout: "inherit",
    //     stderr: "inherit",
    //   })
    //   if ((await proc.exited) !== 0) throw new Error("cargo build -p romacode-cli failed")
    // }
    //
    // export type Sandbox = { root: string
}
pub type Sandbox = String /* { root: string */; // original: type Sandbox = { root: string
// Original TypeScript signature (async in the original, returns Promise<Sandbox>).
pub fn sandbox(_env: String /* Record<string */, _string______: String) {
    // const parent = process.env.PARITY_SANDBOX_DIR ?? "/tmp"
    //   await mkdir(parent, { recursive: true })
    //   const root = await mkdtemp(path.join(parent, "romacode-rs-sandbox-"))
    //   const dirs = {
    //     home: "home",
    //     config: "home/.config",
    //     data: "home/.local/share",
    //     state: "home/.local/state",
    //     cache: "home/.cache",
    //     tmp: "tmp",
    //     work: "work",
    //   }
    //   const paths = Object.fromEntries(Object.entries(dirs).map(([key, dir]) => [key, path.join(root, dir)])) as Record<
    //     keyof typeof dirs,
    //     string
    //   >
    //   await Promise.all(Object.values(paths).map((dir) => mkdir(dir, { recursive: true })))
    //   return {
    //     root,
    //     cwd: paths.work,
    //     env: {
    //       PATH: process.env.PATH ?? "/usr/bin:/bin",
    //       LANG: "C.UTF-8",
    //       HOME: paths.home,
    //       // The TS home for discovery and the global skill folders (`@romacode/util/global`).
    //       ROMACODE_TEST_HOME: paths.home,
    //       XDG_CONFIG_HOME: paths.config,
    //       XDG_DATA_HOME: paths.data,
    //       XDG_STATE_HOME: paths.state,
    //       XDG_CACHE_HOME: paths.cache,
    //       TMPDIR: paths.tmp,
    //       ROMACODE_CLI_NAME: "romacode",
    //       ROMACODE_DISABLE_AUTOUPDATE: "1",
    //       ...env,
    //     },
    //   }
}
pub fn withServer(_args: Vec<String>, _url: String) {
    // if (url === undefined) return args
    //   if (args.includes("$SERVER")) return args.map((arg) => (arg === "$SERVER" ? url : arg))
    //   return [...args, "--server", url]
}
pub type Context = String /* { server?: string */; // original: type Context = { server?: string
pub fn normalize(_text: String, _context: Context) {
    // return [
    //     ...(context.server ? [[context.server, "<server>"] as const] : []),
    //     [context.root, "<root>"] as const,
    //     [/127\.0\.0\.1:\d+/g, "127.0.0.1:<port>"] as const,
    //     [/\b(ses|msg|prt|per|frm|evt|prj|proj|wrk|pty|tool|call)_[A-Za-z0-9]{6,}\b/g, "<$1>"] as const,
    //     [/\b\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d+)?Z\b/g, "<time>"] as const,
    //     // Not three parts of a longer dotted number, such as `127.0.0.1`.
    //     [/(?<![\d.])\bv?\d+\.\d+\.\d+(-[\w.]+)?\b(?!\.\d)/g, "<version>"] as const,
    //     [/\b\d+(\.\d+)?\s?(ms|s)\b/g, "<duration>"] as const,
    //   ].reduce((current, [pattern, replacement]) => current.replaceAll(pattern, replacement), text)
}
pub fn nameOf(_file: String) {
    // const relative = path.relative(path.join(rs, "parity/scenarios"), file)
    //   return (relative.startsWith("..") ? path.basename(file) : relative).replace(/\.(cli|pty)\.ts$/, "")
}
pub const parityRoot_SOURCE: &str = r#"path.join(rs, "parity")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// How P-CLI and P-PTY start the two clients: the TS CLI from source and the Rust `romacode-native`, each
// in a fresh home with its own XDG roots, so neither reads or writes the user's config, state, or service.



const rs = path.resolve(import.meta.dir, "../..")
const cli = path.resolve(rs, "../cli")



// `bun run src/index.ts` as `packages/cli`'s `dev` script runs it, from the scenario's working
// directory. The bunfig preload (`packages/cli/bunfig.toml`) would resolve from that directory, so it
// is passed resolved; `--no-install` keeps Bun from auto-installing anything it cannot resolve.


// Builds the debug `romacode-native` (and the other debug binaries scenarios run) once per run, unless
// ROMACODE_RS_BIN names a binary.
ing> }

// A temporary root with `home`, the XDG roots, `tmp`, and `work` (the working directory). The
// environment starts empty, so no ROMACODE_* variable of the calling session leaks in.
//
// The root must not lie under the user's home: the TS server discovers `.agents`, `.claude`, and
// `.romacode` in every ancestor of the working directory and watches them, so a sandbox under
// `~/.cache/tmp` watched `~/.agents/skills` and `~/.romacode`. PARITY_SANDBOX_DIR moves it.
//
// The root is private to its run, never inside the shared `/tmp/romacode-parity` tree: that tree holds
// the runners' test reports and the leftovers of failed runs, and a cleanup of it (or a recursive
// removal still walking it) deleted live clients' working directory mid-run (C.15/enum and
// D131/plugins, 20261122-004827: the wizard's second instance failed `current_dir`, and TS died on
// `process.cwd` while it loaded).


// `$SERVER` in the arguments becomes the fake server's URL; without it, `--server <url>` goes last.


 root: string }

// Plan 7.5: the values that differ between runs or between the clients for no user-visible reason."#;

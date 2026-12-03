//! Rust counterpart of the TypeScript module `romacode/packages/core/src/shell/select.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "path"
//   import { readFile } from "fs/promises"
//   import { statSync } from "fs"
//   import { Context, Effect, Layer, Schema } from "effect"
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Global } from "@romacode/util/global"
//   import { Bus } from "../bus.js"
//   import { State } from "../state.js"
//   import { isAppExecutionAlias, which } from "../util/which.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Item {
    pub path: String,
    pub name: String,
    pub acceptable: bool,
}
pub const Options_SOURCE: &str = r#"Schema.Struct({
  gitbash: Schema.optional(Schema.String),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Options = String /* typeof Options.Type */; // original: type Options = typeof Options.Type
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Editor {
    pub configure: String /* (shell: string) => void */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ResolveInput {
    pub priority: String /* "config" | "compat" */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub resolve: String /* (input: ResolveInput) => Effect.Effect<string> */,
    pub list: Option<String /* () => Effect.Effect<Item[]> */>,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const Event_SOURCE: &str = r#"{
  /** The configured shell changed, so whatever names the shell can refresh. */
  Updated: Bus.ephemeral({ type: "shell-select.updated", schema: {} }),
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn gitbash(_options: Options, _bin: String) {
    // if (process.platform !== "win32") return
    //   if (options?.gitbash) return options.gitbash
    //   const git = findExecutable("git", bin)
    //   if (!git) return
    //   const file = path.join(git, "..", "..", "bin", "bash.exe")
    //   if (stat(file)?.size) return file
}
pub fn name(_file: String) {
    // // A Windows machine names its shell the Windows way (`C:\…\pwsh.exe`) whatever this server runs on.
    //   if (process.platform === "win32" || /^[A-Za-z]:[\\/]|\\|\.exe$/i.test(file))
    //     return path.win32.parse(FSUtil.windowsPath(file)).name.toLowerCase()
    //   return path.basename(file).toLowerCase()
}
pub fn login(_file: String) {
    // return meta(file)?.login === true
}
pub fn ps(_file: String) {
    // return meta(file)?.ps === true
}
pub fn args(_file: String, _command: String) {
    // const n = name(file)
    //   if (n === "cmd") return ["/c", command]
    //   if (ps(file)) return ["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", command]
    //   // zsh aborts the whole line on an unmatched glob; pass it through literally as bash does.
    //   if (n === "zsh") return ["+o", "nomatch", "-c", command]
    //   return ["-c", command]
}
pub fn environment(_bin: String, _filter: String /* { compatible?: boolean } */) {
    // return select(process.env.SHELL, undefined, filter, bin)
}
pub fn resolve(_input: ResolveInput, _configShell: String, _options: Options, _bin: String) {
    // const filter = input.priority === "compat" ? { compatible: true } : undefined
    //   if (configShell) return select(configShell, options, filter, bin)
    //   if (options?.gitbash) return select(process.env.SHELL, options, filter, bin)
    //   const cached = input.priority === "compat" ? defaultCompatible : defaultConfigured
    //   if (cached && cached.bin === bin) return cached.value
    //   const value = environment(bin, filter)
    //   if (input.priority === "compat") defaultCompatible = { bin, value }
    //   if (input.priority === "config") defaultConfigured = { bin, value }
    //   return value
}
// Original TypeScript signature (async in the original, returns Promise<Item[]>).
pub fn list(_options: Options, _bin: String) {
    // const shells = process.platform === "win32" ? win(options, bin) : await unix()
    //   return shells.filter((shell) => executable(shell, options, bin)).map((shell) => info(shell, options, bin))
}
pub fn configured(_options: Options) {
    // return makeLocationNode({ service: Service, layer: layer(options), deps: [Global.node, Bus.node] })
}
pub const node_SOURCE: &str = r#"configured()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const META: Record<string, { deny?: boolean; login?: boolean; ps?: boolean }> = {
  bash: { login: true },
  dash: { login: true },
  fish: { deny: true, login: true },
  ksh: { login: true },
  nu: { deny: true },
  powershell: { ps: true },
  pwsh: { ps: true },
  sh: { login: true },
  zsh: { login: true },
}

type Data = {
  shell?: string
}





function stat(file: string) {
  return statSync(file, { throwIfNoEntry: false }) ?? undefined
}

function findExecutable(name: string, bin?: string) {
  return which(name, undefined, bin)
}

function full(file: string, options?: Options, bin?: string) {
  if (process.platform !== "win32") return file
  const shell = FSUtil.windowsPath(file)
  if (path.win32.dirname(shell) !== ".") {
    if (shell.startsWith("/") && name(shell) === "bash") return gitbash(options, bin) || shell
    return shell
  }
  if (name(shell) === "bash") return gitbash(options, bin) || findExecutable(shell, bin) || shell
  return findExecutable(shell, bin) || shell
}

function meta(file: string) {
  return META[name(file)]
}

function compatible(file: string) {
  return meta(file)?.deny !== true
}

function rooted(file: string) {
  return path.isAbsolute(FSUtil.windowsPath(file))
}

function executable(file: string, options?: Options, bin?: string) {
  const shell = full(file, options, bin)
  if (rooted(shell)) {
    // Check the alias first: stat throws EACCES for it.
    if (isAppExecutionAlias(shell) || stat(shell)?.isFile()) return shell
    return
  }
  return findExecutable(shell, bin) ?? undefined
}

function win(options?: Options, bin?: string) {
  return Array.from(
    new Set(
      [
        findExecutable("pwsh", bin),
        findExecutable("powershell", bin),
        gitbash(options, bin),
        process.env.COMSPEC || "cmd.exe",
      ]
        .filter((item): item is string => Boolean(item))
        .map((file) => full(file, options, bin)),
    ),
  )
}

async function unix() {
  const text = await readFile("/etc/shells", "utf8").catch(() => "")
  if (text) return Array.from(new Set(text.split("\n").filter((line) => line.trim() && !line.startsWith("#"))))
  return ["/bin/bash", "/bin/zsh", "/bin/sh"]
}

function select(file: string | undefined, options?: Options, opts?: { compatible?: boolean }, bin?: string) {
  if (file && (!opts?.compatible || compatible(file))) {
    const shell = executable(file, options, bin)
    if (shell) return shell
  }
  if (process.platform === "win32") return win(options, bin)[0]
  return fallback(bin)
}



function fallback(bin?: string) {
  if (process.platform === "darwin") return "/bin/zsh"
  const bash = findExecutable("bash", bin)
  if (bash) return bash
  return "/bin/sh"
}







function info(file: string, options?: Options, bin?: string): Item {
  const item = full(file, options, bin)
  const n = name(item)
  return {
    path: item,
    name: executable(n, options, bin) ? n : item,
    acceptable: compatible(item),
  }
}



// Resolve afresh so removing a shell does not leave terminals using a stale cached path.


let defaultConfigured: { bin?: string; value: string } | undefined
let defaultCompatible: { bin?: string; value: string } | undefined


resolve.reset = () => {
  defaultConfigured = undefined
  defaultCompatible = undefined
}



const layer = (options?: Options) =>
  Layer.effect(
    Service,
    Effect.gen(function* () {
      const global = yield* Global.Service
      const bus = yield* Bus.Service
      const state = State.create<Data, Editor>({
        name: "shell-select",
        initial: () => ({}),
        notify: State.changes(
          (data) => data.shell ?? null,
          () => bus.publish(Event.Updated, {}).pipe(Effect.asVoid),
        ),
        editor: (editor) => ({
          configure: (shell) => {
            editor.shell = shell
          },
        }),
      })
      return Service.of({
        transform: state.transform,
        reload: state.reload,
        resolve: (input) => Effect.sync(() => resolve(input, state.get().shell, options, global.bin)),
        list: () => Effect.promise(() => list(options, global.bin)),
      })
    }),
  )"#;

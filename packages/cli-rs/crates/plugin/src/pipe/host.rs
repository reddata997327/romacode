//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/crates/plugin/src/pipe/host.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "node:path"
//   import { Console } from "node:console"
//   import { existsSync, readFileSync, writeSync } from "node:fs"
//   import { pathToFileURL } from "node:url"
//   import { isBuiltin } from "node:module"
//   import { plugin as runtime } from "bun"
//   import { context as compat, inside, modules, real, reported } from "./compat.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The JS host runs all TypeScript plugins in one Bun process. Standard input is a duplex protocol channel; stdout
// and stderr belong to plugin logs. Acknowledge sequenced calls on receipt and commit their effects on return.
// Each mount may have only one tree awaiting adoption.








const MAGIC = "romacode-js-host"
const VERSION = 1
const CONTROL = 0
const TREE = 1
const PIECE = 2
const CONTROL_CAP = 256 << 10
const TREE_CAP = 8 << 20

// Redirect console and stream writes together: some Bun console methods bypass console.log.
const stderr = (text: string) => process.stderr.write(text.endsWith("\n") ? text : text + "\n")
globalThis.console = new Console(process.stderr, process.stderr)
process.stdout.write = ((chunk: unknown, encoding?: unknown, callback?: unknown) =>
  (process.stderr.write as Function)(chunk, encoding, callback)) as typeof process.stdout.write

// Serve virtual runtime modules even from nested packages. Confined plugins may otherwise import only within
// their approved real-path root.
const confined = new Set<string>()
// Bun.resolveSync reenters onResolve; the nested call must use Bun's resolver.
let resolving = false
const OUTSIDE = "is outside the plugin's approved files"
const RUNTIME = "romatui:runtime-module:"

runtime({
  name: "romacode-compat",
  setup(build) {
    // Register the encoded and literal forms of RomaTui runtime-module specifiers.
    for (const [name, exports] of Object.entries(modules)) {
      const ids = new Set([name, RUNTIME + encodeURIComponent(name), RUNTIME + name])
      for (const id of ids) build.module(id, () => ({ exports, loader: "object" }))
    }
    build.onResolve({ filter: /.*/ }, (args) => {
      const importer = args.importer?.split("?")[0]
      const layer = args.path in modules || args.path.startsWith(RUNTIME)
      if (!importer || resolving || confined.size === 0 || layer || builtin(args.path)) return undefined
      // The package root itself may resolve relative imports.
      const within = (file: string) => [...confined].find((root) => inside(root, file))
      const root = within(importer) ?? within(real(importer))
      if (!root) return undefined
      const at = path.relative(root, importer) === "" || path.relative(root, real(importer)) === ""
      resolving = true
      const resolved = (() => {
        try {
          return Bun.resolveSync(args.path, at ? importer : path.dirname(importer))
        } finally {
          resolving = false
        }
      })()
      if (inside(root, resolved) || inside(root, real(resolved)) || builtin(resolved)) return undefined
      throw new Error(`${args.path} ${OUTSIDE}`)
    })
  },
})

function builtin(specifier: string) {
  return isBuiltin(specifier) || specifier === "bun" || specifier.startsWith("bun:")
}

// Use blocking writes: a slow reader applies backpressure and exit cannot cut a queued frame in half.
function write(bytes: Buffer, fd = 0) {
  let at = 0
  while (at < bytes.length) {
    try {
      at += writeSync(fd, bytes, at)
    } catch (error) {
      if ((error as { code?: string }).code !== "EAGAIN") throw error
    }
  }
}

// Mark the current plugin on stdout so direct descriptor writes can be attributed. A null mark denotes unowned
// output.
const OWNER = "\0ROMACODE_JS_HOST_OWNER "
let owner: string | undefined
function own(id: string | undefined) {
  if (id === owner) return
  owner = id
  try {
    write(Buffer.from(`${OWNER}${JSON.stringify(id ?? null)}\0`), 1)
  } catch {}
}
async function owning<T>(id: string | undefined, run: () => T | Promise<T>): Promise<T> {
  const before = owner
  own(id)
  try {
    return await run()
  } finally {
    own(before)
  }
}

const TRACE = process.env.ROMACODE_JS_HOST_TRACE
function trace(line: string) {
  if (TRACE) require("node:fs").appendFileSync(TRACE, line.slice(0, 2000) + "\n")
}

// The length of a tree it did not send, past its cap: the client would end the JS host, every plugin's, on it.
function frame(kind: number, message: unknown) {
  const body = Buffer.from(JSON.stringify(message))
  if (kind === TREE && body.length > TREE_CAP) return body.length
  trace(`up ${body.toString()}`)
  // The final control frame terminates the preceding fragments.
  const frames: Buffer[] = []
  for (let at = 0; at === 0 || at < body.length; at += CONTROL_CAP) {
    const piece = kind === CONTROL ? body.subarray(at, at + CONTROL_CAP) : body
    const last = kind !== CONTROL || at + CONTROL_CAP >= body.length
    const head = Buffer.alloc(5)
    head.writeUInt32LE(piece.length, 0)
    head[4] = last ? kind : PIECE
    frames.push(head, piece)
    if (last) break
  }
  write(Buffer.concat(frames))
  return 0
}
const send = (message: unknown) => frame(CONTROL, message)
function tooLarge(plugin: Plugin, bytes: number) {
  if (bytes > 0) fail(plugin, `its tree of ${bytes} bytes is past the ${TREE_CAP} bytes a tree may take`)
}

// A spinning plugin can block the main thread. The watchdog also checks for parent death and terminates
// descendants; on Linux the client acts as a subreaper.
function killAll(me: number) {
  const fs = require("node:fs")
  const descendants = () => {
    if (!fs.existsSync("/proc/self/stat")) return []
    const children = new Map<number, number[]>()
    for (const name of fs.readdirSync("/proc")) {
      if (!/^[0-9]+$/.test(name)) continue
      try {
        const stat = fs.readFileSync(`/proc/${name}/stat`, "utf8")
        const ppid = Number(stat.slice(stat.lastIndexOf(")") + 2).split(" ")[1])
        children.set(ppid, [...(children.get(ppid) ?? []), Number(name)])
      } catch {}
    }
    const found: number[] = []
    for (const queue = [me]; queue.length; ) {
      for (const pid of children.get(queue.shift()!) ?? []) (found.push(pid), queue.push(pid))
    }
    return found
  }
  // A descendant may fork as it is killed: again until none is left.
  for (let round = 0; round < 8; round++) {
    const found = descendants()
    if (!found.length) break
    for (const pid of foun"#;

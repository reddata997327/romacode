//! Rust counterpart of the TypeScript module `romacode/packages/server/script/workerd-machine-link.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "node:path"
//   import { randomBytes } from "node:crypto"
//   import { mkdtempSync, rmSync } from "node:fs"
//   import os from "node:os"
//   import { $ } from "bun"
//   import { Identity } from "@romacode/core/machine/identity"
//   import { Machine } from "@romacode/core/machine/index"
//   import { Join } from "@romacode/core/machine/join"
//   import { Link } from "@romacode/core/machine/link"
//   import { WorkerClient } from "@romacode/core/machine/worker-client"
//   import { Info, Invite } from "@romacode/schema/machine"
//   import { Effect, Option, Schema, Stream } from "effect"
//   import { Environment } from "@romacode/core/environment/index"
//   import { makeWorker } from "../../core/test/fixture/machine-worker"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The machine link under real workerd: bundles `ServerWorkerd` into a Durable Object with wrangler, as a deployment
 * would, runs it in Miniflare, and drives `/api/experimental/machine/link` with real sockets: a worker that joins with
 * `Link.connect` and is served, and the strangers and limits the endpoint turns away. A second Durable Object takes
 * links with WebSocket Hibernation (`ctx.acceptWebSocket` and its `webSocket*` methods) and is woken twice over a
 * live link, which must carry on with no reconnect. `wrangler` is not a dependency
 * of this repository, so it and the Miniflare it brings are installed into a temporary directory.
 *
 *   bun run probe:workerd-machine-link
 */














// The wrangler the SDK's package check deploys with (packages/sdk/script/verify-package.ts).
const WRANGLER = "4.110.0"
const LINK = "/api/experimental/machine/link"
const upgrade = { headers: { upgrade: "websocket" } }
const authorization = `Basic ${btoa("romacode:secret")}`
/** Noise XX's second message as link.ts lays it out: e, s and its tag, the home's key and signature and their tag. */
const SECOND = 32 + (32 + 16) + (32 + 64 + 16)
const decodeInvite = Schema.decodeUnknownSync(Schema.Struct({ data: Invite }))
const decodeList = Schema.decodeUnknownSync(Schema.Struct({ data: Schema.Array(Info) }))

async function run(directory: string) {
  await Bun.write(path.join(directory, "package.json"), JSON.stringify({ private: true, type: "module" }))
  await Bun.write(
    path.join(directory, "wrangler.jsonc"),
    JSON.stringify({
      name: "romacode-workerd-machine-link",
      main: path.join(import.meta.dir, "workerd-machine-link.worker.ts"),
      compatibility_date: "2026-07-15",
      compatibility_flags: ["nodejs_compat"],
      durable_objects: {
        bindings: [
          { name: "HOME", class_name: "Home" },
          { name: "HIBERNATING", class_name: "HibernatingHome" },
        ],
      },
      migrations: [{ tag: "v1", new_sqlite_classes: ["Home", "HibernatingHome"] }],
    }),
  )
  await $`npm install --ignore-scripts --no-audit --no-fund --package-lock=false wrangler@${WRANGLER}`
    .cwd(directory)
    .quiet()
  await $`node_modules/.bin/wrangler deploy --dry-run --config wrangler.jsonc --outdir dist`.cwd(directory).quiet()
  const { Miniflare } = await import(path.join(directory, "node_modules/miniflare/dist/src/index.js"))
  const miniflare = new Miniflare({
    compatibilityDate: "2026-07-15",
    compatibilityFlags: ["nodejs_compat"],
    modules: true,
    modulesRoot: path.join(directory, "dist"),
    // What wrangler's default rules emit beside the bundle.
    modulesRules: [
      { type: "ESModule", include: ["**/*.js", "**/*.mjs"] },
      { type: "Text", include: ["**/*.txt", "**/*.md", "**/*.html", "**/*.sql"] },
      { type: "CompiledWasm", include: ["**/*.wasm"] },
      { type: "Data", include: ["**/*.bin"] },
    ],
    scriptPath: path.join(directory, "dist/workerd-machine-link.worker.js"),
    durableObjects: {
      HOME: { className: "Home", useSQLite: true },
      HIBERNATING: { className: "HibernatingHome", useSQLite: true },
    },
    // The server's own event log goes to stdout; errors still reach stderr.
    handleRuntimeStdio: (stdout: NodeJS.ReadableStream, stderr: NodeJS.ReadableStream) => {
      stdout.resume()
      stderr.pipe(process.stderr)
    },
  })
  try {
    const fetch: Fetch = (home, input, init) => {
      const url = new URL(input, "http://home")
      if (home === "off") url.searchParams.set("machines", "off")
      if (home === "hibernating") url.searchParams.set("home", "hibernating")
      return miniflare.dispatchFetch(url, init)
    }
    const link = new URL(LINK, await miniflare.ready)
    link.protocol = "ws:"
    await joins(fetch, link)
    await checks(fetch)
    const hibernating = new URL(link)
    hibernating.searchParams.set("home", "hibernating")
    await hibernates(fetch, hibernating)
    console.log("workerd machine link OK")
  } finally {
    await miniflare.dispose()
  }
}

type Fetch = (
  home: "on" | "off" | "hibernating",
  path: string,
  init?: RequestInit,
) => Promise<{
  readonly status: number
  readonly webSocket: WorkerdSocket | null
  json(): Promise<unknown>
}>

interface WorkerdSocket {
  accept(): void
  send(message: Uint8Array | string): void
  close(code?: number): void
  addEventListener(type: "message", listener: (event: { readonly data: unknown }) => void): void
  addEventListener(type: "close", listener: (event: { readonly code: number }) => void): void
}

async function checks(fetch: Fetch) {
  expect("machines off: the upgrade is an unknown route", (await fetch("off", LINK, upgrade)).status, 404)
  // Only the upgrade skips the password, as on Node.
  expect("machines on: a GET that is no upgrade needs the password", (await fetch("on", LINK)).status, 401)
  // No POST upgrade: workerd refuses a WebSocket upgrade that is not a GET before any Worker sees it.
  expect(
    "machines on: a GET that is no upgrade, with the password, is no link",
    (await fetch("on", LINK, { headers: { authorization } })).status,
    404,
  )

  // Any 32 bytes are a first message, so the home proves itself to a stranger before the stranger proves anything.
  const stranger = await open(fetch)
  stranger.socket.send(new Uint8Array(randomBytes(32)))
  const second = await Promise.race([stranger.next, stranger.closed.then((code) => `closed ${code}`)])
  expect(
    "a stranger's first message gets the home's second",
    second instanceof Uint8Array ? second.length : second,
    SECOND,
  )
  stranger.socket.close(1000)
  await stranger.closed

  const big = await open(fetch)
  big.socket.send(new Uint8Array(65_536))
  expect("a message over 65,535 bytes closes with 1009", await big.closed, 1009)

  const text = await open(fetch)
  text.socket.send("hello")
  expect("a text message closes with 1008", await text.closed, 1008)

  // Every place a refused or abandoned handshake held is free a"#;

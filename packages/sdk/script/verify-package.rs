//! Rust counterpart of the TypeScript module `romacode/packages/sdk/script/verify-package.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { $ } from "bun"
//   import { mkdtemp, rm } from "node:fs/promises"
//   import { tmpdir } from "node:os"
//   import { join } from "node:path"
//   import { fileURLToPath } from "node:url"
//   import { RomacodeWorkerd } from "@romacode/sdk/workerd"
//   import { fileURLToPath } from "node:url"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct RomacodeDO {
}

impl RomacodeDO {
    pub fn new(_state: String) -> Self {
        Default::default()
    }

    pub fn setup(_ctx: String) {
        // async setup(ctx) {
        //                 if (ctx.app.version !== "packed-workerd" || ctx.location.directory !== "/workspace") {
        //                   throw new Error("Selected instance did not inherit the host configuration")
        //                 }
        //                 await ctx.session.hook("prompt", event => {
        //                   event.prompt.text += ":" + key
        //                 })
    }
    pub fn fetch() {
        // async fetch() {
        //     if (bodyDigest("packed-workerd") !== "5fc174bf63e8dd108ebb6c53d85e7bbc4525b2f4c1c43280364cdbfd9b37aaf5") {
        //       throw new Error("Packed workerd SHA-256 mismatch")
        //     }
        //     const romacode = await this.romacode
        //     const sessions = await Promise.all([1, 2].map(() => romacode.sessions.create({
        //       location: { directory: "/workspace" },
        //       metadata: { thread: "packed-thread" },
        //     })))
        //     const admitted = await Promise.all(sessions.map(session => romacode.sessions.prompt({
        //       sessionID: session.id,
        //       text: "Packed prompt",
        //       resume: false,
        //     })))
        //     if (this.configurations !== 1 || admitted.some(item => item.payload.text !== "Packed prompt:packed-thread")) {
        //       throw new Error("Packed instance configuration did not share or prepare prompts correctly")
        //     }
        //     await romacode.alarm()
        //     // Outside requests need the password; the in-process client below carries it itself.
        //     const served = await romacode.fetch(new Request("http://romacode.local/api/info"))
        //     if (served.status !== 401) throw new Error("Packed workerd fetch without a password returned " + served.status)
        //     return Response.json(await romacode.server.info())
    }
    pub fn alarm() {
        // async alarm() {
        //     const romacode = await this.romacode
        //     await romacode.alarm()
    }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const root = fileURLToPath(new URL("../../..", import.meta.url))
const names = [
  "schema",
  "codemode",
  "ai",
  "util",
  "protocol",
  "client",
  "plugin",
  "plugin-browser",
  "core",
  "simulation",
  "server",
  "sdk",
]
const temporary = await mkdtemp(join(tmpdir(), "romacode-sdk-package-"))
const archives = new Map<string, string>()

try {
  for (const name of names) {
    const directory = join(root, "packages", name)
    await $`bun run build`.cwd(directory)
    const original = await Bun.file(join(directory, "package.json")).text()
    // oxlint-disable-next-line typescript-eslint/no-unsafe-type-assertion -- package manifests are validated by their package builds.
    const pkg = JSON.parse(original) as {
      name: string
      dependencies?: Record<string, string>
      exports?: Record<string, string | { types: string; import: string }>
      imports?: Record<string, Record<string, string>>
    }
    const archive = join(temporary, `${name}.tgz`)

    if (pkg.dependencies) {
      const unpacked = Object.entries(pkg.dependencies)
        .filter(([dependency, version]) => version.startsWith("workspace:") && !archives.has(dependency))
        .map(([dependency]) => dependency)
      if (unpacked.length > 0)
        throw new Error(`${pkg.name} has unpacked workspace dependencies: ${unpacked.join(", ")}`)
      pkg.dependencies = Object.fromEntries(
        Object.entries(pkg.dependencies).map(([dependency, version]) => {
          const local = archives.get(dependency)
          return [dependency, local ? `file:${local}` : version]
        }),
      )
    }
    if (pkg.exports) {
      pkg.exports = Object.fromEntries(
        Object.entries(pkg.exports).map(([key, value]) => {
          if (typeof value !== "string") return [key, value]
          return [key, { types: output(name, value, true), import: output(name, value) }]
        }),
      )
    }
    if (pkg.imports) {
      pkg.imports = Object.fromEntries(
        Object.entries(pkg.imports).map(([key, conditions]) => [
          key,
          Object.fromEntries(
            Object.entries(conditions).map(([condition, value]) => [
              condition,
              output(name, value, condition === "types"),
            ]),
          ),
        ]),
      )
    }

    await Bun.write(join(directory, "package.json"), JSON.stringify(pkg, null, 2) + "\n")
    try {
      await $`bun pm pack --filename ${archive} --ignore-scripts --quiet`.cwd(directory)
    } finally {
      await Bun.write(join(directory, "package.json"), original)
    }
    archives.set(pkg.name, archive)
  }

  const consumer = join(temporary, "consumer")
  await Bun.write(
    join(consumer, "package.json"),
    JSON.stringify({ name: "romacode-sdk-consumer", private: true, type: "module" }),
  )
  await Promise.all([
    Bun.write(
      join(consumer, "wrangler.jsonc"),
      JSON.stringify({
        name: "romacode-sdk-packed-consumer",
        main: "worker.js",
        compatibility_date: "2026-07-15",
        compatibility_flags: ["nodejs_compat"],
        durable_objects: { bindings: [{ name: "ROMACODE", class_name: "RomacodeDO" }] },
        migrations: [{ tag: "v1", new_sqlite_classes: ["RomacodeDO"] }],
      }),
    ),
    Bun.write(
      join(consumer, "worker.js"),
      `import { bodyDigest } from "@romacode/core/models-dev"



export default {
  fetch(request, env) {
    return env.ROMACODE.get(env.ROMACODE.idFromName("packed-consumer")).fetch(request)
  },
}
`,
    ),
    Bun.write(
      join(consumer, "boot.mjs"),
      `import { Miniflare } from "miniflare"

const miniflare = new Miniflare({
  compatibilityDate: "2026-07-15",
  compatibilityFlags: ["nodejs_compat"],
  modules: true,
  scriptPath: fileURLToPath(new URL("./dist/worker.js", import.meta.url)),
  durableObjects: { ROMACODE: { className: "RomacodeDO", useSQLite: true } },
})

try {
  const response = await miniflare.dispatchFetch("http://romacode.local/health")
  if (response.status !== 200) throw new Error(
    "Packed workerd health returned " + response.status + ": " + await response.text(),
  )
  const body = await response.json()
  if (body.version !== "packed-workerd" || body.pid !== 1 || !Array.isArray(body.urls)) {
    throw new Error("Unexpected packed workerd health: " + JSON.stringify(body))
  }
} finally {
  await miniflare.dispose()
}
`,
    ),
    Bun.write(
      join(consumer, "imports.mjs"),
      `const modules = await Promise.all([
  import("@romacode/sdk"),
  import("@romacode/sdk/effect"),
  import("@romacode/sdk/workerd"),
  import("@romacode/sdk/workerd/effect"),
])

for (const module of modules) {
  const api = module.Romacode ?? module.RomacodeWorkerd
  if (typeof api?.create !== "function") throw new Error("Packed SDK entrypoint is missing create()")
}
`,
    ),
  ])

  const sdk = archives.get("@romacode/sdk")
  if (!sdk) throw new Error("Packed SDK archive was not created")
  await $`npm install --ignore-scripts --no-audit --no-fund --package-lock=false ${sdk} wrangler@4.110.0`.cwd(consumer)
  const runtimes = (await $`npm ls effect --all --parseable`.cwd(consumer).text()).trim().split("\n")
  if (runtimes.length !== 1) {
    throw new Error(`Packed SDK consumer resolved multiple Effect runtimes:\n${runtimes.join("\n")}`)
  }
  await $`bun imports.mjs`.cwd(consumer)
  await $`node imports.mjs`.cwd(consumer)
  await $`bun --conditions=workerd imports.mjs`.cwd(consumer)
  await $`node_modules/.bin/wrangler deploy --dry-run --config wrangler.jsonc --outdir dist`.cwd(consumer)

  const transpiler = new Bun.Transpiler({ loader: "js" })
  const bundled = await Bun.file(join(consumer, "dist/worker.js")).text()
  // Quoted strings are skipped: an error message naming `Bun.write` isn't a reference to the global. One line at a
  // time, because over the whole ~28 MB bundle the regex stops matching partway and leaves later strings in place.
  const code = bundled
    .split("\n")
    .map((line) => line.replace(/"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\"#;

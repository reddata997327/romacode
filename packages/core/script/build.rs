//! Rust counterpart of the TypeScript module `romacode/packages/core/script/build.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { $ } from "bun"
//   import { rm } from "node:fs/promises"
//   import path from "node:path"
//   import { fileURLToPath } from "node:url"
//   import { bundledModelsSnapshot, modelsSnapshotPlugin } from "./models-snapshot"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"process.chdir(fileURLToPath(new URL("..", import.meta.url)))

await rm("dist", { recursive: true, force: true })
await $`bun tsc -p tsconfig.build.json`

const root = path.resolve("src")
const files = await Array.fromAsync(new Bun.Glob("**/*.ts").scan({ cwd: root, absolute: true }))
const result = await Bun.build({
  entrypoints: files.filter((file) => !file.endsWith(".d.ts")),
  root,
  outdir: "dist",
  target: "node",
  format: "esm",
  packages: "external",
  external: [
    "#sqlite",
    "#pty",
    "#claude-agent-sdk",
    "#persistent-pty-binary",
    "#fff",
    "#photon-wasm",
    "#client-tls",
    "#websocket-constructor",
    "#x25519",
    "#v1-migration",
  ],
  splitting: true,
  plugins: [modelsSnapshotPlugin(await bundledModelsSnapshot())],
  loader: {
    ".txt": "text",
    ".md": "text",
  },
  naming: {
    entry: "[dir]/[name].[ext]",
    chunk: "chunks/[name]-[hash].[ext]",
    asset: "assets/[name]-[hash].[ext]",
  },
})
if (!result.success) throw new AggregateError(result.logs, "Failed to build Core")"#;

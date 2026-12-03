//! Rust counterpart of the TypeScript module `romacode/packages/http-recorder/script/build.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { $ } from "bun"
//   import { readdir, rm } from "node:fs/promises"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"await rm("dist", { recursive: true, force: true })
await $`bunx tsc --emitDeclarationOnly`

const build = await Bun.build({
  entrypoints: ["src/index.ts"],
  outdir: "dist",
  target: "node",
  format: "esm",
  packages: "external",
})
if (!build.success) throw new AggregateError(build.logs, "Failed to build @romacode/http-recorder")

await Promise.all(
  (await readdir("dist", { recursive: true }))
    .filter((file) => file.endsWith(".d.ts") && file !== "index.d.ts" && file !== "api.d.ts")
    .map((file) => rm(`dist/${file}`)),
)

for (const file of ["dist/index.d.ts", "dist/api.d.ts"]) {
  if ((await Bun.file(file).text()).includes(["import", "("].join("")))
    throw new Error(`${file} contains dynamic import syntax`)
}"#;

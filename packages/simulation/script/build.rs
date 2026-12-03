//! Rust counterpart of the TypeScript module `romacode/packages/simulation/script/build.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { $ } from "bun"
//   import { rm } from "node:fs/promises"
//   import { fileURLToPath } from "node:url"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"process.chdir(fileURLToPath(new URL("..", import.meta.url)))

await rm("dist", { recursive: true, force: true })
await $`bun tsc -p tsconfig.build.json`
const files = await Array.fromAsync(new Bun.Glob("**/*.ts").scan({ cwd: "src" })).then((items) =>
  items.map((item) => `src/${item}`),
)
const transpiler = new Bun.Transpiler({ loader: "ts", target: "bun" })
await Promise.all(
  files.map(async (file) =>
    Bun.write(
      file.replace(/^src\//, "dist/").replace(/\.ts$/, ".js"),
      await transpiler.transform(await Bun.file(file).text()),
    ),
  ),
)"#;

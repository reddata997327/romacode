//! Rust counterpart of the TypeScript module `romacode/packages/http-recorder/script/pack.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { $ } from "bun"
//   import { fileURLToPath } from "node:url"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const pack_SOURCE: &str = r#"async () => {
  process.chdir(dir)
  await $`bun run build`
  const original = await Bun.file("package.json").text()
  // oxlint-disable-next-line typescript-eslint/no-unsafe-type-assertion -- package.json is validated by the package schema and build checks.
  const pkg = JSON.parse(original) as {
    readonly version: string
    exports: Record<string, string | { readonly types: string"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const withPackedArchive_SOURCE: &str = r#"async <A>(use: (archive: string) => Promise<A>) => {
  const archive = await pack()
  try {
    return await use(archive)
  } finally {
    const file = Bun.file(archive)
    if (await file.exists()) await file.delete()
  }
}

if (import.meta.main) await pack()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const dir = fileURLToPath(new URL("..", import.meta.url))

 readonly import: string }>
  }

  for (const [key, value] of Object.entries(pkg.exports)) {
    if (typeof value !== "string") continue
    const file = value.replace("./src/", "./dist/").replace(/\.ts$/, "")
    pkg.exports[key] = { types: `${file}.d.ts`, import: `${file}.js` }
  }
  await Bun.write("package.json", JSON.stringify(pkg, null, 2))
  try {
    await $`bun pm pack`
    return fileURLToPath(new URL(`../romacode-http-recorder-${pkg.version}.tgz`, import.meta.url))
  } finally {
    await Bun.write("package.json", original)
  }
}"#;

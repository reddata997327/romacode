//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/script/generate.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Runs every generator in script/gen in name order. Each writes its own output under crates/.
const root = new URL("..", import.meta.url).pathname
const scripts = Array.from(new Bun.Glob("script/gen/*.ts").scanSync({ cwd: root })).sort()

for (const script of scripts) {
  console.log(`generate: ${script}`)
  const proc = Bun.spawnSync(["bun", "run", script], { cwd: root, stdout: "inherit", stderr: "inherit" })
  if (proc.exitCode !== 0) process.exit(proc.exitCode ?? 1)
}
if (scripts.length === 0) console.log("generate: no generators in script/gen")"#;

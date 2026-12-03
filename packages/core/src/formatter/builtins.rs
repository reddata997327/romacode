//! Rust counterpart of the TypeScript module `romacode/packages/core/src/formatter/builtins.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import { ChildProcess } from "effect/process"
//   import { isRecord } from "@romacode/util/record"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Npm } from "@romacode/util/npm"
//   import { AppProcess } from "@romacode/util/process"
//   import { which } from "../util/which.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Info {
    pub name: String,
    pub environment: Option<String /* Record<string, string> */>,
    pub extensions: Vec<String /* readonly string */>,
    pub enabled: String /* Effect.Effect<string[] | false> */,
}
pub fn make(_input______readonly_directory__string___readonly_worktree__string___readonly_fs__FSUtil_Interface___readonly_npm__Npm_Interface___readonly_processes__AppProcess_Interface___readonly_bin__string__: String) {
    // const disabled = false as const
    //   const findExecutable = (name: string) => which(name, undefined, input.bin)
    //   const findUp = (target: string) => input.fs.findUp(target, input.directory, input.worktree)
    //   const readText = (file: string) => input.fs.readFileString(file).pipe(Effect.orElseSucceed(() => ""))
    //   const commandOutput = (command: string[]) =>
    //     input.processes
    //       .run(
    //         ChildProcess.make(command[0], command.slice(1), {
    //           cwd: input.directory,
    //           extendEnv: true,
    //           stdin: "ignore",
    //         }),
    //       )
    //       .pipe(Effect.option)
    //
    //   const gofmt = executable("gofmt", [".go"], ["-w", "$FILE"], findExecutable)
    //
    //   const mix = executable(
    //     "mix",
    //     [".ex", ".exs", ".eex", ".heex", ".leex", ".neex", ".sface"],
    //     ["format", "$FILE"],
    //     findExecutable,
    //   )
    //
    //   const prettier: Info = {
    //     name: "prettier",
    //     environment: { BUN_BE_BUN: "1" },
    //     extensions: WEB_EXTENSIONS,
    //     enabled: Effect.gen(function* () {
    //       for (const file of yield* findUp("package.json")) {
    //         if (!hasDependency(yield* input.fs.readJson(file), "prettier")) continue
    //         const bin = yield* input.npm.which("prettier")
    //         if (bin) return [bin, "--write", "$FILE"]
    //       }
    //       return disabled
    //     }).pipe(Effect.orElseSucceed(() => disabled)),
    //   }
    //
    //   const oxfmt: Info = {
    //     name: "oxfmt",
    //     environment: { BUN_BE_BUN: "1" },
    //     extensions: [".js", ".jsx", ".mjs", ".cjs", ".ts", ".tsx", ".mts", ".cts"],
    //     enabled: Effect.gen(function* () {
    //       for (const file of yield* findUp("package.json")) {
    //         if (!hasDependency(yield* input.fs.readJson(file), "oxfmt")) continue
    //         const bin = yield* input.npm.which("oxfmt")
    //         if (bin) return [bin, "$FILE"]
    //       }
    //       return disabled
    //     }).pipe(Effect.orElseSucceed(() => disabled)),
    //   }
    //
    //   const biome: Info = {
    //     name: "biome",
    //     environment: { BUN_BE_BUN: "1" },
    //     extensions: WEB_EXTENSIONS,
    //     enabled: Effect.gen(function* () {
    //       const found = yield* Effect.forEach(["biome.json", "biome.jsonc"], findUp, { concurrency: "unbounded" })
    //       if (!found.some((items) => items.length > 0)) return disabled
    //       const bin = yield* input.npm.which("@biomejs/biome")
    // // ... (truncated 131 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Prettier and Biome format the same web languages.
const WEB_EXTENSIONS = [
  ".js",
  ".jsx",
  ".mjs",
  ".cjs",
  ".ts",
  ".tsx",
  ".mts",
  ".cts",
  ".html",
  ".htm",
  ".css",
  ".scss",
  ".sass",
  ".less",
  ".vue",
  ".svelte",
  ".json",
  ".jsonc",
  ".yaml",
  ".yml",
  ".toml",
  ".xml",
  ".md",
  ".mdx",
  ".graphql",
  ".gql",
]



function executable(
  name: string,
  extensions: readonly string[],
  args: string[],
  findExecutable: (name: string) => string | null,
): Info {
  return {
    name,
    extensions,
    enabled: Effect.sync(() => {
      const match = findExecutable(name)
      return match ? [match, ...args] : false
    }),
  }
}

function hasDependency(input: unknown, dependency: string) {
  return hasRecordKey(input, "dependencies", dependency) || hasRecordKey(input, "devDependencies", dependency)
}

function hasRecordKey(input: unknown, field: string, key: string) {
  if (!isRecord(input)) return false
  return isRecord(input[field]) && key in input[field]
}"#;

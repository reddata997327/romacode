//! Rust counterpart of the TypeScript module `romacode/packages/core/test/fixture/git.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { $ } from "bun"
//   import { execFile } from "child_process"
//   import fs from "fs/promises"
//   import path from "path"
//   import { promisify } from "util"
//   import { pathToFileURL } from "url"
//   import { Repository } from "@romacode/core/repository"
//   import { Effect } from "effect"
//   import { tmpdir } from "./tmpdir"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (async in the original).
pub fn initGit(_directory: String, ____args__string__: String) {
    // await $`git init ${args} ${directory}`.quiet()
    //   await fs.appendFile(path.join(directory, ".git", "config"), repositoryConfig)
}
// Original TypeScript signature (async in the original).
pub fn gitRemote(_root: String) {
    // const origin = path.join(root, "origin.git")
    //   const source = path.join(root, "source")
    //   await git(root, "init", "--bare", origin)
    //   await initGit(source)
    //   await fs.writeFile(path.join(source, "README.md"), "one\n")
    //   await git(source, "add", "README.md")
    //   await git(source, "commit", "-m", "initial")
    //   await git(source, "branch", "-M", "main")
    //   await git(source, "remote", "add", "origin", pathToFileURL(origin).href)
    //   await git(source, "push", "-u", "origin", "main")
    //   await git(root, "--git-dir", origin, "symbolic-ref", "HEAD", "refs/heads/main")
    //   return {
    //     root,
    //     source,
    //     remote: pathToFileURL(origin).href,
    //     reference: { ...Repository.parseRemote("owner/repo"), remote: pathToFileURL(origin).href },
    //   }
}
pub fn withRemote(_body: String /* (fixture: Awaited<ReturnType<typeof gitRemote>>) => Effect.Effect<A */, _E: String, _R_: String) {
    // return Effect.acquireUseRelease(
    //     Effect.promise(async () => {
    //       const root = await tmpdir()
    //       return { root, fixture: await gitRemote(root.path) }
    //     }),
    //     (input) => body(input.fixture),
    //     (input) => Effect.promise(() => input.root[Symbol.asyncDispose]()),
    //   )
}
pub fn read(_file: String) {
    // return Effect.promise(() => fs.readFile(file, "utf8")).pipe(Effect.map((content) => content.replace(/\r\n/g, "\n")))
}
// Original TypeScript signature (async in the original).
pub fn initRepo(_directory: String) {
    // await initGit(directory)
    //   await $`git commit --allow-empty -m root`.cwd(directory).quiet()
}
// Original TypeScript signature (async in the original).
pub fn commit(_source: String, _content: String, _message: String) {
    // await fs.writeFile(path.join(source, "README.md"), content)
    //   await git(source, "add", "README.md")
    //   await git(source, "commit", "-m", message)
    //   await git(source, "push")
}
// Original TypeScript signature (async in the original).
pub fn branch(_source: String, _name: String, _content: String) {
    // await git(source, "checkout", "-b", name)
    //   await fs.writeFile(path.join(source, "README.md"), content)
    //   await git(source, "add", "README.md")
    //   await git(source, "commit", "-m", name)
    //   await git(source, "push", "-u", "origin", name)
}
// Original TypeScript signature (async in the original).
pub fn git(_cwd: String, ____args__string__: String) {
    // await exec("git", args, { cwd })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const exec = promisify(execFile)

// Appended to the new repository's own config instead of running one `git config` process per key, which costs
// tens of milliseconds each on Windows. Repositories created by production code still have no identity.
const repositoryConfig = `[core]
	fsmonitor = false
[commit]
	gpgsign = false
[user]
	email = test@romacode.test
	name = Test
`"#;

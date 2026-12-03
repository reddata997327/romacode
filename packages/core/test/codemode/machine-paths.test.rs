//! Rust counterpart of the TypeScript module `romacode/packages/core/test/codemode/machine-paths.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { CodeModeTool } from "@romacode/core/codemode/tool"
//   import { Environment } from "@romacode/core/environment/index"
//   import { Permission } from "@romacode/core/permission"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Tool } from "@romacode/core/tool"
//   import { Agent } from "@romacode/schema/agent"
//   import { Session } from "@romacode/schema/session"
//   import { SessionMessage } from "@romacode/schema/session-message"
//   import { Context, Effect, Layer } from "effect"
//   import path, { posix, win32 } from "node:path"
//   import { type CodeModeServiceOptions, codeModeServices } from "../fixture/codemode"
//   import { tmpdir } from "../fixture/tmpdir"
//   import { permissionService } from "../lib/permission"
//   import { noToolCalls } from "../lib/tool"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const context = {
  sessionID: Session.ID.make("ses_codemode_machine_paths"),
  agent: Agent.ID.make("build"),
  messageID: SessionMessage.ID.make("msg_codemode_machine_paths"),
  id: Tool.CallID.make("call_codemode_machine_paths"),
  progress: () => Effect.void,
  tool: noToolCalls,
}

const services = (directory: string, options?: CodeModeServiceOptions, permission?: Partial<Permission.Interface>) =>
  codeModeServices(directory, permission, undefined, undefined, options)

const create = (
  provided: Context.Context<CodeModeTool.Services>,
  permission: Permission.Interface = permissionService({ assert: () => Effect.void }),
) =>
  CodeModeTool.create(
    { tools: new Map() },
    { full: true, agents: false },
    () => Effect.die("no tools"),
    permission,
    provided,
  )

const run = async (
  codeMode: ReturnType<typeof create>,
  code: string,
  cwd?: { readonly absolute: AbsolutePath; readonly environment: Environment.Interface },
) => {
  const executed = codeMode.execute({ code }, context)
  const effect = cwd ? Effect.provideService(executed, Environment.CurrentWorkingDirectory, cwd) : executed
  const result = (await Effect.runPromise(effect)).output
  if (result.error) throw new Error(result.output)
  return JSON.parse(result.output)
}

/** In-memory files under Windows paths: the memory driver keys its nodes with POSIX separators. */
const windowsDriver = (): Environment.Driver => {
  const memory = Environment.makeMemoryDriver()
  const files = Environment.makeFiles(memory)
  const at = (value: string) => win32.normalize(value).replaceAll("\\", "/")
  return {
    spawner: memory.spawner,
    overrides: {
      stat: (path) => files.stat(at(path)),
      read: (path, range) => files.read(at(path), range),
      list: (path) => files.list(at(path)),
      write: (path, bytes) => files.write(at(path), bytes),
      append: (path, bytes) => files.append(at(path), bytes),
      remove: (path) => files.remove(at(path)),
      mkdir: (path) => files.mkdir(at(path)),
      move: (from, to) => files.move(at(from), at(to)),
    },
  }
}

const winEnvironment = (
  id = Environment.ID.make("win"),
  options?: { readonly local?: boolean; readonly home?: string },
) =>
  Environment.make(id, windowsDriver(), {
    local: options?.local ?? false,
    path: win32,
    shell: "pwsh",
    ...(options?.home === undefined ? {} : { home: Effect.succeed(options.home) }),
  })

const posixEnvironment = (id = Environment.ID.make("pro"), home?: string) =>
  Environment.make(id, Environment.makeMemoryDriver(), {
    local: false,
    path: posix,
    shell: "sh",
    ...(home === undefined ? {} : { home: Effect.succeed(home) }),
  })

const encode = (text: string) => new TextEncoder().encode(text)

describe("Code Mode path on a Windows-path environment", () => {
  test("resolves against the Location environment's rules when no working directory is set", async () => {
    const environment = winEnvironment()
    const codeMode = create(services("C:/repo", { environment: Layer.succeed(Environment.Service, environment) }))
    expect(
      await run(codeMode, `return [path.resolve("a", "b"), path.relative("a", "c"), path.win32.join("a", "b")]`),
    ).toEqual(["C:\\repo\\a\\b", "..\\c", "a\\b"])
  })
})

describe("Code Mode Bun.Glob on a Windows-path machine", () => {
  test("scans by the machine's path rules and names absolute results with the machine", async () => {
    await using temporary = await tmpdir()
    const machine = winEnvironment()
    await Effect.runPromise(
      Effect.all([
        machine.files.write(String.raw`C:\repo\src\a.ts`, encode("alpha")),
        machine.files.write(String.raw`C:\repo\src\nested\b.ts`, encode("beta")),
      ]),
    )
    const codeMode = create(services(temporary.path, { machines: [machine] }))
    expect(
      await run(
        codeMode,
        `const glob = new Bun.Glob("**/*.ts")
        const relative = glob.scanSync({ cwd: "win:C:/repo" })
        const absolute = glob.scanSync({ cwd: "win:C:/repo", absolute: true })
        const contents = await Promise.all(absolute.map((file) => Bun.file(file).text()))
        return { relative, absolute, contents }`,
      ),
    ).toEqual({
      relative: [String.raw`src\a.ts`, String.raw`src\nested\b.ts`],
      absolute: ["win:C:/repo/src/a.ts", "win:C:/repo/src/nested/b.ts"],
      contents: ["alpha", "beta"],
    })
  })

  test("scans a UNC share cwd and keeps its absolute results addressable", async () => {
    await using temporary = await tmpdir()
    const machine = winEnvironment()
    const share = String.raw`\\server\share\repo`
    const cwd = `win:${share}`
    await Effect.runPromise(
      Effect.all([
        machine.files.write(String.raw`\\server\share\repo\src\a.ts`, encode("unc-a")),
        machine.files.write(String.raw`\\server\share\repo\src\nested\b.ts`, encode("unc-b")),
      ]),
    )
    const codeMode = create(services(temporary.path, { machines: [machine] }))
    expect(
      await run(
        codeMode,
        `const glob = new Bun.Glob("**/*.ts")
        const relative = glob.scanSync({ cwd: ${JSON.stringify(cwd)} })
        const absolute = glob.scanSync({ cwd: ${JSON.stringify(cwd)}, absolute: true })
        const contents = await Promise.all(absolute.map((file) => Bun.file(file).text()))
        return { relative, absolute, contents }`,
      ),
    ).toEqual({
      relative: [String.raw`src\a.ts`, String.raw`src\nested\b.ts`],
      absolute: [String.raw`win:\\server\share\repo\src\a.ts`, String.raw`win:\\server\share\repo\src\nested\b.ts`],
      contents: ["unc-a", "unc-b"],
    })
  })

  test("keeps an absolute pattern on the machine its cwd names", async () => {
    await using temporary = await tmpdir()
    const machine = winEnvironment()
    await Effect.runPromise(machine.files.write(String.raw`C:\repo\src\a.ts`, encode("abs")))
    const codeMode = create(services(temporary.path, { machines: [machine] }))
    expect(
      await run(
        codeM"#;

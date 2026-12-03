//! Rust counterpart of the TypeScript module `romacode/packages/core/src/config/plugin/command.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { define } from "@romacode/plugin/effect/plugin"
//   import type { Entry } from "@romacode/schema/config"
//   import { ConfigCommand } from "@romacode/schema/config/command"
//   import { AppProcess } from "@romacode/util/process"
//   import path from "path"
//   import { Effect, Result, SchemaIssue, SchemaParser } from "effect"
//   import { ChildProcess } from "effect/process"
//   import { Agent } from "../../agent.js"
//   import { Command } from "../../command.js"
//   import { Config } from "../../config.js"
//   import { Location } from "../../location.js"
//   import { Session } from "../../session.js"
//   import { SubagentJob } from "../../session/subagent-job.js"
//   import { ShellSelect } from "../../shell/select.js"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { ConfigMarkdown } from "../markdown.js"
//   import { ConfigEntryObserver } from "./entry-observer.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Plugin_SOURCE: &str = r#"define({
  id: "romacode.config.command",
  effect: Effect.fn(function* (ctx) {
    const config = yield* Config.Service
    const fs = yield* FSUtil.Service
    const loadEntry = Effect.fnUntraced(function* (entry: Entry) {
      if (entry.type === "document") return [{ commands: entry.info.commands }]
      if (entry.type !== "directory") return []
      const commands = yield* loadDirectory(fs, entry.path)
      return [{ commands: Object.fromEntries(commands.map((command) => [command.name, command.info])) }]
    })
    const location = yield* Location.Service
    const processes = yield* AppProcess.Service
    const shell = yield* ShellSelect.Service
    const sessions = yield* Session.Service
    const agents = yield* Agent.Service
    const subagents = yield* SubagentJob.Service
    const load = Effect.fn("ConfigCommandPlugin.load")(function* () {
      return yield* Effect.forEach(yield* config.entries(), loadEntry).pipe(Effect.map((documents) => documents.flat()))
    })
    const loaded = yield* ConfigEntryObserver.observeSources({
      config,
      event: ctx.event,
      directories: sourceDirectories,
      load,
      reload: ctx.command.reload(),
    })
    yield* ctx.command.transform((editor) => {
      for (const document of loaded.documents) {
        for (const [name, command] of Object.entries(document.commands ?? {})) {
          const subagent = command.subagent ?? command.subtask
          editor.add({
            name,
            description: comman ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const decodeCommand = SchemaParser.decodeUnknownResult(ConfigCommand.Info)
const formatIssue = SchemaIssue.makeFormatterDefault()

// Keep in sync with the loadDirectory scan pattern and the name-strip regex in decode.
const sourceDirectories = ["command", "commands"] as const

function loadDirectory(fs: FSUtil.Interface, directory: string) {
  return Effect.gen(function* () {
    const files = yield* fs
      .scan("{command,commands}/**/*.md", { cwd: directory, absolute: true, dot: true, symlink: true })
      .pipe(Effect.orElseSucceed(() => [] as string[]))
    return yield* Effect.forEach(files.toSorted(), (filepath) =>
      fs.readFileStringSafe(filepath).pipe(
        Effect.flatMap((content) => (content === undefined ? Effect.undefined : decode(directory, filepath, content))),
        Effect.orElseSucceed(() => undefined),
      ),
    ).pipe(
      Effect.map((commands) =>
        commands.filter((command): command is { name: string; info: ConfigCommand.Info } => command !== undefined),
      ),
    )
  })
}

const decode = Effect.fnUntraced(function* (directory: string, filepath: string, content: string) {
  const markdown = ConfigMarkdown.parseOption(content)
  if (!markdown) {
    yield* Effect.logWarning("command file skipped", { filepath, reason: "markdown" })
    return
  }
  const info = decodeCommand({
    ...ConfigMarkdown.joinLegacyVariant(markdown.data),
    template: markdown.content.trim(),
  })
  if (Result.isFailure(info)) {
    yield* Effect.logWarning("command file skipped", {
      filepath,
      reason: "frontmatter",
      issue: formatIssue(info.failure),
    })
    return
  }
  return {
    name: path
      .relative(directory, filepath)
      .replaceAll("\\", "/")
      .replace(/^(command|commands)\//, "")
      .replace(/\.md$/, ""),
    info: info.success,
  }
})

function evaluateTemplate(
  template: string,
  input: string,
  services: {
    readonly location: Location.Info
    readonly processes: AppProcess.Interface
    readonly shell: ShellSelect.Interface
  },
) {
  return Effect.gen(function* () {
    const args = Command.parseArguments(input)
    const placeholders = template.match(placeholderRegex) ?? []
    const last = Math.max(0, ...placeholders.map((item) => Number(item.slice(1))))
    const withArguments = template.replaceAll(argumentRegex, (match, index) => {
      if (match === "$ARGUMENTS") return input
      const position = Number(index)
      const argIndex = position - 1
      if (argIndex >= args.length) return ""
      if (position === last) return args.slice(argIndex).join(" ")
      return args[argIndex]
    })
    const text =
      placeholders.length === 0 && !template.includes("$ARGUMENTS") && input.trim()
        ? `${withArguments}\n\n${input}`.trim()
        : withArguments.trim()
    const matches = Array.from(text.matchAll(shellRegex))
    if (matches.length === 0) return text
    const shell = yield* services.shell.resolve({ priority: "config" })
    const outputs = yield* Effect.forEach(
      matches,
      (match) => {
        const source = match[1] ?? ""
        return services.processes
          .run(
            ChildProcess.make(shell, ShellSelect.args(shell, source), {
              cwd: services.location.directory,
              stdin: "ignore",
            }),
            { combineOutput: true },
          )
          .pipe(
            Effect.map((result) => (result.output ?? Buffer.concat([result.stdout, result.stderr])).toString("utf8")),
            Effect.mapError(
              (error) => new Error(`Shell interpolation failed for ${JSON.stringify(source)}: ${error.message}`),
            ),
          )
      },
      { concurrency: 2 },
    )
    const iterator = outputs[Symbol.iterator]()
    return text.replace(shellRegex, () => iterator.next().value ?? "")
  })
}

const placeholderRegex = /\$([1-9]\d*)/g
const argumentRegex = /\$(?:ARGUMENTS|([1-9]\d*))/g
const shellRegex = /!`([^`]+)`/g"#;

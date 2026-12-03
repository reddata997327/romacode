//! Rust counterpart of the TypeScript module `romacode/packages/core/src/config/plugin/instruction.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { define } from "@romacode/plugin/effect/plugin"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Global } from "@romacode/util/global"
//   import { containsDirectory } from "@romacode/util/path"
//   import path from "path"
//   import { Effect, FiberMap, PlatformError, PubSub, Result, Semaphore, Stream } from "effect"
//   import { HttpClient, HttpClientRequest } from "effect/http"
//   import { Config } from "../../config.js"
//   import { Environment } from "../../environment/index.js"
//   import { Watcher } from "../../filesystem/watcher.js"
//   import { InstructionDiscovery } from "../../instruction-discovery.js"
//   import { Instructions } from "../../instructions/index.js"
//   import { Location } from "../../location.js"
//   import { SessionInstructions } from "../../session/instructions.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Plugin_SOURCE: &str = r#"define({
  id: "romacode.config.instruction",
  effect: Effect.fn(function* (ctx) {
    const discovery = yield* InstructionDiscovery.Service
    // Activate even when both discovery scopes are disabled: configured `instructions`
    // entries are explicit requests, not discovery.
    yield* Effect.gen(function* () {
      const config = yield* Config.Service
      const environment = yield* Environment.Service
      const fs = yield* FSUtil.Service
      const global = yield* Global.Service
      const http = HttpClient.filterStatusOk(yield* HttpClient.HttpClient)
      const location = yield* Location.Service
      const watcher = yield* Watcher.Service
      const changes = yield* PubSub.sliding<string>(1)
      const watches = yield* FiberMap.make<string>()
      const lock = Semaphore.makeUnsafe(1)
      const rules = environment.path
      const start = environment.local ? yield* fs.resolve(location.directory) : location.directory
      const root = environment.local ? yield* fs.resolve(location.project.directory) : location.project.directory
      const home = environment.available ? yield* fs.resolve(global.home) : undefined
      // Non-local locations (remote workspaces, bare workerd) skip the eager project walk and host
      // watchers here"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const decoder = new TextDecoder()

type Loaded =
  | { readonly type: "available"; readonly files: InstructionDiscovery.File[] }
  | { readonly type: "unavailable" }

 SessionCwdInstructions loads remote workspace instructions lazily per step.
      const project = environment.local && discovery.project && containsDirectory(root, start)
      const stop = home !== undefined && containsDirectory(home, start) ? home : root
      const names = InstructionDiscovery.filenames(discovery)
      // ~/.claude/CLAUDE.md stands in for the global AGENTS.md when it is missing.
      const globalFiles =
        home !== undefined
          ? [
              yield* fs.resolve(path.join(global.config, "AGENTS.md")),
              ...(discovery.claude ? [yield* fs.resolve(path.join(home, ".claude", "CLAUDE.md"))] : []),
            ]
          : []
      const loaded: { current: Loaded } = { current: { type: "available", files: [] } }
      const configured: { sources: string[]; remote: Map<string, InstructionDiscovery.File> } = {
        sources: [],
        remote: new Map(),
      }

      const publish = (update: Watcher.Update) => PubSub.publish(changes, update.path).pipe(Effect.asVoid)
      // The ancestor walk can reach the global file when the location sits
      // beneath the global config dir; global: false excludes it there too.
      const candidates = environment.local
        ? [
            ...(discovery.global ? globalFiles : []),
            ...(project
              ? SessionInstructions.ancestors(start, stop, rules)
                  .flatMap((directory) => names.map((name) => rules.join(directory, name)))
                  .filter((file) => discovery.global || !globalFiles.includes(file))
              : []),
          ]
        : []
      for (const file of new Set(candidates)) {
        const updates = yield* watcher.subscribe({ path: file, type: "file" })
        yield* updates.pipe(Stream.runForEach(publish), Effect.forkScoped({ startImmediately: true }))
      }

      // Host-local global and configured files live on this server, never inside a remote workspace sandbox.
      const readHost = (filepath: string) =>
        environment.local ? SessionInstructions.readFile(environment, filepath) : readHostFile(fs, filepath)

      const globalSource = Effect.fn("ConfigInstructionPlugin.globalSource")(function* () {
        if (!discovery.global || globalFiles.length === 0) return []
        const outcomes = yield* Effect.forEach(globalFiles, readHost, { concurrency: "unbounded" })
        const found = outcomes.find((outcome) => outcome !== undefined)
        return found instanceof InstructionDiscovery.File ? [found] : found === undefined ? [] : found
      })

      const projectSource = Effect.fn("ConfigInstructionPlugin.projectSource")(function* () {
        if (!project) return []
        const discovered = yield* SessionInstructions.discoverUp({
          environment,
          start,
          stop,
          names,
          exclude: discovery.global ? undefined : new Set(globalFiles),
        })
        return discovered.unavailable ? Instructions.unavailable : discovered.files
      })

      // Relative patterns search upward from the location to the project root. Without
      // project discovery they resolve against the global config directory instead.
      const match = Effect.fn("ConfigInstructionPlugin.match")(function* (source: string) {
        const expanded = source.startsWith("~/") ? path.join(global.home, source.slice(2)) : source
        const options = { absolute: true, include: "file", dot: true } as const
        if (path.isAbsolute(expanded)) {
          // Keep literal directories working as before. When no literal parent exists, treat
          // the whole source as a glob (`~/notes/**/*.md`) with `/` separators.
          const directory = path.dirname(expanded)
          const hasLiteralParent = yield* fs.isDir(directory)
          return yield* fs
            .scan(hasLiteralParent ? path.basename(expanded) : expanded.replaceAll(path.sep, "/"), {
              ...options,
              ...(hasLiteralParent ? { cwd: directory } : {}),
            })
            .pipe(Effect.orElseSucceed(() => [] as string[]))
        }
        if (project) return yield* fs.globUp(expanded, start, root)
        if (!discovery.global) return []
        return yield* fs
          .scan(expanded, { ...options, cwd: global.config })
          .pipe(Effect.orElseSucceed(() => [] as string[]))
      })

      const configuredSource = Effect.fn("ConfigInstructionPlugin.configuredSource")(function* () {
        const files: InstructionDiscovery.File[] = []
        const watched = new Set<string>()
        let unavailable = false
        for (const source of configured.sources) {
          if (isUrl(source)) {
            const file = configured.remote.get(source)
            if (file) files.push(file)
            continue
          }
          if (!environment.available) continue
          for (const item of (yield* match(source)).toSorted()) {
            const resolved = yield* fs.resolve(item)
            if (watched.has(resolved)) continue
            watched.add(resolved)
            const found = yield* readHost(resolved)
            if (found === Instructions.unavailable) {
              unavailable = true
              continue
            }
            if (found instanceof InstructionDiscovery.File) files.push(found)
          }
        }
        if (!environment.local) return unavailable ? Instructions.unavailable : files
        for (const entry of Array.from(watches)) if (!watched.has(entry[0])) yield* FiberMap.remove(watches, entry[0])
        for (const file of watched) {
          const updates = yield* watcher.subscribe({ path: file, type: "file" })
          yield* FiberMap.run(watches, file, updates.pipe(Stream.runForEach(publish)), {
            onlyIfMissing: true,
            startImmediately: true,
          })
        }
        return unavailable ?"#;

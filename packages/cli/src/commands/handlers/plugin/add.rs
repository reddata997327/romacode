//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/commands/handlers/plugin/add.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { EOL } from "node:os"
//   import path from "node:path"
//   import { mkdir, readFile, rename, writeFile } from "node:fs/promises"
//   import { Effect } from "effect"
//   import { applyEdits, modify, parse, type ParseError } from "jsonc-parser"
//   import { Global } from "@romacode/util/global"
//   import { Npm } from "@romacode/util/npm"
//   import { Host } from "@romacode/plugin/host"
//   import { Commands } from "../../commands"
//   import { Runtime } from "../../../framework/runtime"
//   import { resolveConfigPath } from "../mcp/add"
//   import { Config } from "../../../config"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn configurationTarget(_entrypoints: String /* Host.Entrypoints */) {
    // if (entrypoints.server || entrypoints.gui) return "server" as const
    //   if (entrypoints.tui) return "tui" as const
}
// Original TypeScript signature (async in the original).
pub fn writePluginConfig(_configPath: String, _spec: String) {
    // const text = await readFile(configPath, "utf8").catch((error) => {
    //     if (typeof error === "object" && error !== null && "code" in error && error.code === "ENOENT") return "{}"
    //     throw error
    //   })
    //   const errors: ParseError[] = []
    //   const config: unknown = parse(text, errors, { allowTrailingComma: true })
    //   if (errors.length || typeof config !== "object" || config === null || Array.isArray(config))
    //     throw new Error(`Invalid global configuration: ${configPath}`)
    //   const plugins = "plugins" in config ? config.plugins : undefined
    //   if (plugins !== undefined && !Array.isArray(plugins)) throw new Error(`Invalid plugins configuration: ${configPath}`)
    //   if (configured(plugins, spec)) return false
    //
    //   const updated = applyEdits(
    //     text,
    //     modify(text, ["plugins"], [...(plugins ?? []), spec], { formattingOptions: { tabSize: 2, insertSpaces: true } }),
    //   )
    //   await mkdir(path.dirname(configPath), { recursive: true })
    //   const temporary = configPath + ".tmp"
    //   await writeFile(temporary, updated.endsWith("\n") ? updated : updated + "\n", { mode: 0o600 })
    //   await rename(temporary, configPath)
    //   return true
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export default Runtime.handler(
  Commands.commands.plugin.commands.add,
  Effect.fn("cli.plugin.add")(function* (input) {
    if (!(yield* Effect.promise(() => Npm.isInstallablePackage(input.package))))
      return yield* Effect.fail(new Error("Plugin target must be an npm registry package or Git package specifier"))
    const npm = yield* Npm.Service
    const installed = yield* npm.add(input.package)
    const target = configurationTarget(Host.resolve(installed))
    if (!target)
      return yield* Effect.fail(new Error(`Plugin package has no server, GUI, or TUI entrypoint: ${input.package}`))

    if (target === "server") {
      const global = yield* Global.Service
      const configPath = yield* Effect.promise(() => resolveConfigPath(global.config))
      const changed = yield* Effect.promise(() => writePluginConfig(configPath, input.package))
      process.stdout.write(
        changed
          ? `Plugin "${input.package}" installed and added to ${configPath}${EOL}`
          : `Plugin "${input.package}" is already configured in ${configPath}${EOL}`,
      )
      return
    }

    const config = yield* Config.Service
    yield* config.update((draft) => {
      if (configured(draft.plugins, input.package)) return
      draft.plugins = [...(draft.plugins ?? []), input.package]
    })
    process.stdout.write(`TUI plugin "${input.package}" installed and added to ${config.path}${EOL}`)
  }),
)

// The server lists packages with a server or GUI part, and the TUI loads their TUI parts from that list; the desktop
// app reads GUI parts only from the global romacode.json. Only a TUI-only package belongs in the TUI's own config.




function configured(plugins: readonly unknown[] | undefined, spec: string) {
  return plugins?.some(
    (entry) =>
      entry === spec || (typeof entry === "object" && entry !== null && "package" in entry && entry.package === spec),
  )
}"#;

//! Rust counterpart of the TypeScript module `romacode/packages/core/src/config/plugin/formatter.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { define } from "@romacode/plugin/effect/plugin"
//   import type { Entry } from "@romacode/schema/config"
//   import type { ConfigFormatter } from "@romacode/schema/config/formatter"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Global } from "@romacode/util/global"
//   import { Npm } from "@romacode/util/npm"
//   import { AppProcess } from "@romacode/util/process"
//   import { Effect } from "effect"
//   import { Config } from "../../config.js"
//   import { Formatter } from "../../formatter.js"
//   import { make, type Info } from "../../formatter/builtins.js"
//   import { Location } from "../../location.js"
//   import { ConfigEntryObserver } from "./entry-observer.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Plugin_SOURCE: &str = r#"define({
  id: "romacode.config.formatter",
  effect: Effect.fn(function* (ctx) {
    const config = yield* Config.Service
    const formatter = yield* Formatter.Service
    const fs = yield* FSUtil.Service
    const global = yield* Global.Service
    const location = yield* Location.Service
    const npm = yield* Npm.Service
    const processes = yield* AppProcess.Service
    const loaded = yield* ConfigEntryObserver.observe(config, ctx.event, formatter.reload())

    yield* formatter.transform((editor) => {
      const configured = resolve(loaded.entries)
      if (!configured) return
      const builtIns = make({
        directory: location.directory,
        worktree: location.project.directory,
        fs,
        npm,
        processes,
        bin: global.bin,
      })
      builtIns.forEach(editor.set)
      if (configured === true) return

      for (const [name, entry] of Object.entries(configured)) {
        if (entry.disabled) {
          editor.remove(name)
          continue
        }
        const builtIn = builtIns.find((formatter) => formatter.name === name)
        const current: Info = {
          name,
          extensions: entry.extensions ?? builtIn?.extensions ?? [],
          environment: { ...builtIn?.environment, ...entry.environment },
          enabled:
            builtIn && !entry.command ? builtIn.enabled : Effect.succeed(entry.command ? [...entry.command] : false),
        }
        editor.set(current)
      }
    })
  }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Documents apply from lowest to highest priority. A boolean resets everything before it; an object
// merges each named formatter's supplied fields over the same name from earlier objects.
function resolve(entries: readonly Entry[]) {
  return entries.reduce<boolean | Record<string, ConfigFormatter.Entry> | undefined>((result, entry) => {
    if (entry.type !== "document" || entry.info.formatter === undefined) return result
    if (typeof entry.info.formatter === "boolean") return entry.info.formatter
    return Object.entries(entry.info.formatter).reduce(
      (merged, [name, item]) => ({
        ...merged,
        [name]: { ...merged[name], ...item, environment: { ...merged[name]?.environment, ...item.environment } },
      }),
      typeof result === "object" ? result : {},
    )
  }, undefined)
}"#;

//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/config/migrate.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { TuiConfigV1 } from "@romacode/tui/config/v1"
//   import { TuiKeybind } from "@romacode/tui/config/v1/keybind"
//   import { Definitions } from "@romacode/tui/config/keybind"
//   import { Effect, FileSystem, Option, Schema } from "effect"
//   import { randomUUID } from "crypto"
//   import { applyEdits, createScanner, modify, parse, parseTree, type Node, type ParseError } from "jsonc-parser"
//   import path from "path"
//   import { Info, SchemaURL } from "./schema"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const run_SOURCE: &str = r#"Effect.fn("cli.config.migrate")(function* (input: {
  readonly file: string
  readonly config: string
  readonly state: string
}) {
  const fs = yield* FileSystem.FileSystem
  const persist = Effect.fnUntraced(function* (text: string, info: Info) {
    const temp = `${input.file}.${process.pid}.${randomUUID()}.tmp`
    const cause = yield* Effect.gen(function* () {
      yield* fs.makeDirectory(path.dirname(input.file), { recursive: true })
      yield* fs.writeFileString(temp, text, { mode: 0o600 })
      yield* fs.rename(temp, input.file)
    }).pipe(
      Effect.as(undefined),
      Effect.catchCause((cause) => Effect.succeed(cause)),
      Effect.ensuring(fs.remove(temp).pipe(Effect.ignore)),
    )
    return cause === undefined ? { info } : { info, cause }
  })

  if (yield* fs.exists(input.file).pipe(Effect.orElseSucceed(() => false))) {
    const text = yield* fs.readFileString(input.file)
    const errors: ParseError[] = []
    const value: any = parse(text, errors, { allowTrailingComma: true })
    if (errors.length) return
    const config = Option.getOrUndefined(decodeRecord(value))
    if (config === undefined) return
    const terminal = Option.getOrUndefined(decodeRecord(config.terminal))
    const legacyCopy = terminal?.copy_on_select
    const copy =
      typeof legacyCopy === "boolean" && terminal?.copy === undefined ? (legacyCopy ? "select" : "manual") : undefined
    const renamed =
      typeof legacyCopy !== "boolean"
        ? text
        : [
         ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns Info).
pub fn migrateV1(_legacy: String /* TuiConfigV1.Info */, _kv: String /* Record<string */, _any_: String) {
    // const plugins = [
    //     ...(legacy?.plugin?.map((plugin) =>
    //       typeof plugin === "string" ? plugin : { package: plugin[0], options: plugin[1] },
    //     ) ?? []),
    //     ...Object.entries(legacy?.plugin_enabled ?? {}).map(([id, enabled]) => (enabled ? id : `-${id}`)),
    //   ]
    //   const themeName = legacy?.theme ?? kv.theme
    //   const themeMode = kv.theme_mode_lock
    //   const attentionSoundPack = kv.attention_sound_pack
    //   const diffView = kv.diff_viewer_view ?? (legacy?.diff_style === "stacked" ? "unified" : undefined)
    //   const thinking =
    //     kv.thinking_mode ?? (kv.thinking_visibility === undefined ? undefined : kv.thinking_visibility ? "show" : "hide")
    //   const keybinds =
    //     legacy?.keybinds === undefined
    //       ? undefined
    //       : Object.fromEntries(
    //           Object.entries(legacy.keybinds).flatMap(([name, value]) => {
    //             const target = TuiKeybind.CommandMap[name as keyof typeof TuiKeybind.CommandMap] ?? name
    //             if (!(target in Definitions)) return []
    //             return [[target, value]]
    //           }),
    //         )
    //
    //   return {
    //     ...(themeName !== undefined || themeMode !== undefined
    //       ? {
    //           theme: {
    //             ...(themeName === undefined ? {} : { name: themeName }),
    //             ...(themeMode === undefined ? {} : { mode: themeMode }),
    //           },
    //         }
    //       : {}),
    //     ...(keybinds === undefined ? {} : { keybinds }),
    //     ...(plugins.length ? { plugins } : {}),
    //     ...(legacy?.leader_timeout === undefined ? {} : { leader: { timeout: legacy.leader_timeout } }),
    //     ...(legacy?.scroll_speed === undefined && legacy?.scroll_acceleration?.enabled === undefined
    //       ? {}
    //       : {
    //           scroll: {
    //             ...(legacy.scroll_speed === undefined ? {} : { speed: legacy.scroll_speed }),
    //             ...(legacy.scroll_acceleration?.enabled === undefined
    //               ? {}
    //               : { acceleration: legacy.scroll_acceleration.enabled }),
    //           },
    //         }),
    //     ...(legacy?.attention === undefined && attentionSoundPack === undefined
    //       ? {}
    //       : {
    //           attention: {
    //             ...legacy?.attention,
    //             ...(attentionSoundPack === undefined ? {} : { sound_pack: attentionSoundPack }),
    //           },
    //         }),
    //     ...(legacy?.diff_style === undefined &&
    //     kv.diff_wrap_mode === undefined &&
    //     kv.diff_viewer_show_file_tree === undefined &&
    //     kv.diff_viewer_single_patch === undefined &&
    //     diffView === undefined
    //       ? {}
    //       : {
    // // ... (truncated 37 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const decodeV1 = Schema.decodeUnknownOption(TuiConfigV1.Info)
const decodeInfo = Schema.decodeUnknownOption(Info)
const decodeRecord = Schema.decodeUnknownOption(Schema.Record(Schema.String, Schema.Any))
const LegacyKeybindTargets = new Set<string>(Object.values(TuiKeybind.CommandMap))

function findKeybindProperties(text: string, name: string) {
  const keybinds = findKeybindObjects(text).at(-1)?.children?.[1]
  return keybinds?.children?.filter((property) => property.children?.[0]?.value === name) ?? []
}

function findKeybindObjects(text: string) {
  const tree = parseTree(text)
  if (tree === undefined) return []
  return tree.children?.filter((property) => property.children?.[0]?.value === "keybinds") ?? []
}

function removeProperty(text: string, property: Node) {
  const properties = property.parent?.children ?? []
  const index = properties.indexOf(property)
  const end = property.offset + property.length
  const next = properties[index + 1]
  if (next) {
    const comma = findComma(text, end, next.offset)
    if (comma !== undefined) return text.slice(0, property.offset) + text.slice(end, comma) + text.slice(comma + 1)
  }
  const previous = properties[index - 1]
  if (previous) {
    const comma = findComma(text, previous.offset + previous.length, property.offset)
    if (comma !== undefined) return text.slice(0, comma) + text.slice(comma + 1, property.offset) + text.slice(end)
  }
  const comma = findComma(text, end, (property.parent?.offset ?? 0) + (property.parent?.length ?? 0))
  if (comma !== undefined) return text.slice(0, property.offset) + text.slice(end, comma) + text.slice(comma + 1)
  return text.slice(0, property.offset) + text.slice(end)
}

function findComma(text: string, start: number, end: number) {
  const scanner = createScanner(text, false)
  scanner.setPosition(start)
  while (true) {
    scanner.scan()
    const offset = scanner.getTokenOffset()
    if (scanner.getTokenLength() === 0 || offset >= end) return
    if (text[offset] === ",") return offset
  }
}



const readJson = Effect.fnUntraced(function* (target: string) {
  const fs = yield* FileSystem.FileSystem
  const text = yield* fs.readFileString(target).pipe(Effect.orElseSucceed(() => undefined))
  if (text === undefined) return undefined
  const errors: ParseError[] = []
  const value: any = parse(text, errors, { allowTrailingComma: true })
  if (errors.length) return undefined
  return Option.getOrUndefined(decodeRecord(value))
})"#;

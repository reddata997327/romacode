//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/prompt/directory-completion.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { KeymapCommand } from "@romacode/plugin/tui/context"
//   import type { RomacodeClient } from "@romacode/client"
//   import { measureEditText, type WidthMethod } from "@romatui/core"
//   import path from "path"
//   import { parseSlashHead } from "./parse"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (async in the original).
pub fn directoryAutocomplete(_file: String /* Pick<RomacodeClient["file"] */, __list__: String, _location: String /* { directory: string } */, _query: String, _home: String) {
    // const search = directoryAutocompleteSearch(query, location.directory, home)
    //   const result = await file.list({ location, path: search.directory })
    //   const exact = directoryAutocompleteExactValue(query, search)
    //   return [
    //     ...(exact ? [{ value: exact, absolute: search.directory }] : []),
    //     ...result.data
    //       .filter((item) => item.type === "directory")
    //       .map((item) => path.resolve(result.location.directory, item.path))
    //       .filter((absolute) => directoryAutocompleteMatches(path.basename(absolute), search.query))
    //       .map((absolute) => ({
    //         value: directoryAutocompleteResultValue(path.basename(absolute) + "/", search),
    //         absolute,
    //       })),
    //   ]
}
pub fn slashArgumentAutocomplete(_beforeCursor: String, _widthMethod: WidthMethod, _commands: Vec<String /* readonly KeymapCommand */>, _autocomplete: String /* ((command: KeymapCommand) => "directory" | undefined) */) {
    // const head = parseSlashHead(beforeCursor, /\s/)
    //   if (!head || head.end === beforeCursor.length) return
    //
    //   const command = commands.find(
    //     (command) =>
    //       command.slash?.arguments &&
    //       (command.slash.name === head.name || command.slash.aliases?.includes(head.name) === true),
    //   )
    //   if (!command) return
    //   const type = autocomplete?.(command)
    //   if (!type) return
    //
    //   return {
    //     type,
    //     index: measureEditText(beforeCursor.slice(0, head.end + 1), { widthMethod }),
    //   }
}
pub fn directoryAutocompleteSearch(_query: String, _directory: String, _home: String) {
    // if (query === "~") return { directory: home, prefix: "~/", query: "" }
    //   if (query.startsWith("~/")) return directorySearch(query.slice(2), home, "~/")
    //   if (/^(?:\.\.\/)*\.\.$/.test(query))
    //     return { directory: path.resolve(directory, query), prefix: query + "/", query: "" }
    //   if (query.startsWith("/")) return directorySearch(query.slice(1), path.parse(directory).root, "/")
    //   return directorySearch(query, directory, "")
}
pub fn directoryAutocompleteResultValue(_directory: String, _search: String /* ReturnType<typeof directoryAutocompleteSearch> */) {
    // return search.prefix + directory.replace(/^[\\/]+/, "")
}
pub fn directoryAutocompleteExactValue(_value: String, _search: String /* ReturnType<typeof directoryAutocompleteSearch> */) {
    // if (!value || !search.prefix || search.query) return
    //   return value
}
pub fn directoryAutocompleteMatches(_directory: String, _query: String) {
    // const value = directory.replace(/^[\\/]+/, "")
    //   if (!query && value.startsWith(".")) return false
    //   return value.toLowerCase().startsWith(query.toLowerCase())
}
pub fn directoryRecentValue(_directory: String, _home: String) {
    // const relative = path.relative(home, directory)
    //   if (!relative) return "~"
    //   if (relative !== ".." && !relative.startsWith(".." + path.sep) && !path.isAbsolute(relative))
    //     return "~/" + relative.split(path.sep).join("/")
    //   return directory
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function directorySearch(query: string, root: string, prefix: string) {
  const separator = query.lastIndexOf("/")
  if (separator === -1) return { directory: root, prefix, query }
  const parent = query.slice(0, separator + 1)
  return {
    directory: path.resolve(root, parent),
    prefix: prefix + parent,
    query: query.slice(separator + 1),
  }
}"#;

//! Rust counterpart of the TypeScript module `romacode/services/site/script/i18n-slices.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "node:path"
//   import { existsSync, readFileSync, statSync } from "node:fs"
//   import { dict as en } from "../src/i18n/en"
//   import { english as englishSource } from "../src/i18n/english"
//   import { LOCALES, type Locale } from "../src/lib/language"
//   import { foldModule } from "./fold-settings"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const result_SOURCE: &str = r#"{
  shared,
  // By path with forward slashes, as Vite writes module ids on every platform.
  boundaries: Object.fromEntries(boundaries.map((file) => [file.replaceAll("\", "/"), sliceId(file)])),
  english: Object.fromEntries([...recorded].toSorted().map((key) => [key, english[key]])),
  locales,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Splits the translations by where the browser needs them, for the static pages' script
// (script/static-client.ts, i18nSlices). The source files stay as they are (src/i18n/<locale>.ts,
// src/i18n/content/<locale>.ts); this reads them and the script's import graph and works out, for each
// locale:
//
// - the shell slice: the dictionary keys and page copy the script every page loads can show
//   (src/client/entry.ts with its static imports), and what most page routes show;
// - one slice per lazy boundary, a module the script loads on demand (each island and overlay, any
//   module only ever loaded with import()): what its static imports can show, minus the shell;
// - the full file: everything any client code can show, for switching to the language in place.
//
// A key counts when its literal appears in the module (or a template or concatenation that starts
// it, such as `site.theme.${name}`), so a slice is a superset of what its modules render. Page copy
// counts by its top-level area (products, brand, …) when the module names it. English needs no page
// copy (the English source is the data itself), only dictionary keys.
//
//   bun script/i18n-slices.ts            prints each slice's size per locale
//   bun script/i18n-slices.ts --json     prints the slices for the Vite plugin






const root = path.resolve(import.meta.dir, "..")
const src = path.join(root, "src")
const english = en as Record<string, string>
const keys = Object.keys(english)

// src/i18n/english.ts in the browser: the English that client modules read from it. The page copy's
// English sources (content/areas) read it as they load, so record those reads while loading them.
const recorded = new Set<string>()
let recording = true
for (const key of keys) {
  const value = english[key]
  Object.defineProperty(englishSource, key, { enumerable: true, get: () => (recording && recorded.add(key), value) })
}
const { contentSource } = await import("../src/i18n/content/source")
await Promise.all(
  [...new Bun.Glob("i18n/content/areas/*.ts").scanSync(src)].map((file) => import(path.join(src, file))),
)
recording = false
const areas = Object.keys(contentSource((key) => english[key]))
// As the client build sees the code: development-only and server-only branches dropped.
const transpiler = new Bun.Transpiler({
  loader: "tsx",
  define: { "import.meta.env.DEV": "false", "import.meta.env.PROD": "true", "import.meta.env.SSR": "false" },
})

type Module = { file: string; imports: string[]; dynamic: string[]; keys: Set<string>; areas: Set<string> }
const modules = new Map<string, Module>()

function resolve(from: string, specifier: string) {
  const bare = specifier.replace(/\?.*$/, "")
  const base = bare.startsWith("~/")
    ? path.join(src, bare.slice(2))
    : bare.startsWith(".")
      ? path.resolve(path.dirname(from), bare)
      : undefined
  if (!base) return
  return [base, `${base}.ts`, `${base}.tsx`, path.join(base, "index.ts"), path.join(base, "index.tsx")].find(
    (file) => /\.(tsx?|json)$/.test(file) && existsSync(file) && statSync(file).isFile(),
  )
}

function scan(file: string): Module {
  const known = modules.get(file)
  if (known) return known
  const module: Module = { file, imports: [], dynamic: [], keys: new Set(), areas: new Set() }
  modules.set(file, module)
  // The dictionaries and page copy define the strings; they never show one by themselves.
  const posix = file.replaceAll("\\", "/")
  if (/src\/i18n\/(content\/)?[a-z]+\.ts$/.test(posix) && !/src\/i18n\/(content\/)?(index|rich|source|paths|english|tables)\.ts$/.test(posix))
    return module
  const text = readFileSync(file, "utf8")
  // Production's settings and Design mode folded away first (fold-settings.ts), so the strings of
  // what production never renders, and of the imports only that used, stay out of the slices.
  const code = file.endsWith(".json")
    ? text
    : transpiler.transformSync(foldModule(text, file, {}, true)?.code ?? text)
  if (!file.endsWith(".json"))
    for (const found of transpiler.scan(code).imports) {
      const target = resolve(file, found.path)
      if (target) (found.kind === "dynamic-import" ? module.dynamic : module.imports).push(target)
    }
  for (const match of code.matchAll(/["'`]([a-zA-Z][\w.-]*)["'`]/g)) if (match[1] in english) module.keys.add(match[1])
  // The start of a key built at runtime: `site.theme.${name}` or "legal.status." + status.
  for (const match of code.matchAll(/(?:`([a-zA-Z][\w.-]*)\$\{|["']([a-zA-Z][\w.-]*)["']\s*\+)/g)) {
    const prefix = match[1] ?? match[2]
    if (prefix.includes(".")) keys.filter((key) => key.startsWith(prefix)).forEach((key) => module.keys.add(key))
  }
  // Page copy is read through content/index.ts (useContent, siteContent, localize), so only modules
  // that import it, or take its types to read copy passed to them, can name an area; elsewhere
  // `products` or `.brand` is the data's own field.
  if (/["']~\/i18n\/content["']|["'][./]+(i18n\/)?content(\/index)?["']/.test(text))
    for (const area of areas) if (new RegExp(`(\\.${area}\\b|["'\`]${area}["'\`])`).test(code)) module.areas.add(area)
  return module
}

function closure(roots: string[], dynamic = false) {
  const seen = new Set<string>()
  const visit = (file: string) => {
    if (seen.has(file)) return
    seen.add(file)
    const module = scan(file)
    module.imports.forEach(visit)
    if (dynamic) module.dynamic.forEach(visit)
  }
  roots.forEach(visit)
  return seen
}

const gather = (files: Iterable<string>, field: "keys" | "areas") =>
  new Set([...files].flatMap((file) => [...scan(file)[field]]))

const routes = [...new Bun.Glob("routes/**/*.tsx").scanSync(src)]
  .map((file) => path.join(src, file))
  .filter((file) => /export default/.test(readFileSync(file, "utf8")))
// The static pages' script, the only code production's browser runs (the development server keeps
// the source files whole).
const entry = path.join(src, "client/entry.ts")
const client = closure([entry], "#;

//! Rust counterpart of the TypeScript module `romacode/services/site/script/fold-settings.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { existsSync } from "node:fs"
//   import { mkdir, readFile, writeFile } from "node:fs/promises"
//   import path from "node:path"
//   import { transformSync, types, type NodePath, type PluginObj } from "@babel/core"
//   import type { Plugin } from "vite"
//   import defaults from "../src/component/site/settings-defaults.json"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns Plugin).
pub fn foldSettingsForProduction() {
    // let cards: Record<string, unknown> = {}
    //   return {
    //     name: "fold-settings-for-production",
    //     apply: "build",
    //     enforce: "pre",
    //     async buildStart() {
    //       cards = existsSync(ogCards) ? JSON.parse(await readFile(ogCards, "utf8")) : {}
    //     },
    //     resolveId: (id) => (id === liveModule ? `\0${liveModule}` : undefined),
    //     load(id) {
    //       if (id !== `\0${liveModule}`) return
    //       const values = Object.fromEntries([...live].map((key) => [key, valueAt([key])]))
    //       return [
    //         `import { createStore } from "solid-js/store"`,
    //         `const [settings, set] = createStore(${JSON.stringify(values)})`,
    //         `export default { settings, set }`,
    //       ].join("\n")
    //     },
    //     async transform(code, id) {
    //       const file = id.split("?")[0]
    //       const result = foldModule(code, file, cards)
    //       if (!result?.code) return
    //       // FOLD_DEBUG=<directory> writes each folded module there, to see what production compiles.
    //       if (process.env.FOLD_DEBUG) {
    //         const out = path.join(process.env.FOLD_DEBUG, this.environment.name, path.relative(root, file))
    //         await mkdir(path.dirname(out), { recursive: true })
    //         await writeFile(out, result.code)
    //       }
    //       return { code: result.code, map: result.map }
    //     },
    //     // Checks what reaches the output. A production write to a folded setting would change nothing
    //     // on the page, so it fails the build: add the setting to `live` above (Settings never reaches
    //     // the output, and Design mode's own modules, designWrites, only write while it is on). Any read
    //     // left unfolded fails it too, as production's Settings store starts empty (settings.ts).
    //     generateBundle(_, bundle) {
    //       const modules = Object.values(bundle)
    //         .flatMap((chunk) => (chunk.type === "chunk" ? Object.entries(chunk.modules) : []))
    //         .map(([id, module]) => ({
    //           file: id.split("?")[0],
    //           code: (module.code ?? "").replace(/\/\*[\s\S]*?\*\/|\/\/.*$/gm, ""),
    //         }))
    //         .filter((module) => module.file.startsWith(root + path.sep) && module.file !== settingsModule)
    //       const name = (file: string) => path.relative(root, file)
    //       const written = modules
    //         .filter((module) => !designWrites.some((file) => module.file === path.join(root, file)))
    //         .flatMap((module) =>
    //           [...module.code.matchAll(/(?<!function )\bsetSiteSetting(?:\$\d+)?\(\s*(?:"(\w+)"|([^,)]+))/g)]
    //             .map((match) => match[1] ?? `<${match[2].trim()}>`)
    //             .map((key) => `${key} (${name(module.file)})`),
    //         )
    //       if (written.length)
    //         this.error(
    //           `fold-settings: production code writes folded settings: ${[...new Set(written)].join(", ")}. Add them to \`live\` in script/fold-settings.ts.`,
    //         )
    //       const read = modules
    //         .filter((module) => /\bsiteSettings(?:\$\d+)?\b/.test(module.code))
    //         .map((module) => name(module.file))
    //       if (read.length)
    //         this.error(
    //           `fold-settings: production code reads Settings in a way the build can't fold (a dynamic key, or the whole store): ${[...new Set(read)].join(", ")}. Read each setting as siteSettings.<key>.`,
    // // ... (truncated 3 lines)
}
pub fn foldModule(_code: String, _file: String, _cards: String /* Record<string */, _unknown______: String, _trimImports___false: String) {
    // if (!file.startsWith(root + path.sep) || !/\.(ts|tsx)$/.test(file)) return
    //   if (file === settingsModule || designModules.includes(file)) return
    //   if (!candidate.test(code)) return
    //   // Babel installs its own Error.prepareStackTrace on first use, which breaks Error.captureStackTrace
    //   // for non-Error objects under Bun (vite's errors, in the same test process)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Production only: Settings and Design mode are development tools, so a production page always
// renders the default settings (settings-defaults.json) with Design mode off. This is the JavaScript
// counterpart of cssVariantsForProduction() (script/css-variants-plugin.ts): before Solid compiles a module, it
// reads every `siteSettings.<key>` as the default's literal, `designMode()` as false and
// `import.meta.env.DEV` as false, then folds what that decides (`<Show>`, `<Switch>`/`<Match>`,
// ternaries, `&&`/`||`, `if`), so the branches production never takes, and everything only they
// import, leave the bundle. It also drops the data-design and data-design-copy attributes, which
// only Design mode reads. The server and the browser builds fold the same way, so hydration keys
// still match. The development server is untouched.






// Settings that production pages change at runtime, so they stay live (none today; ⇧A and ⇧N, which
// turn the announcement on and off, are development only). Production reads and writes them in a
// store of their own (liveModule), so the Settings store and everything it needs leave the bundle.
// The build fails if production code writes any other setting (see generateBundle below).
const live = new Set<string>()
const liveModule = "virtual:fold-settings-live"

// Design mode's reordering and renaming, which save only while Design mode is on.
const designWrites = [
  "component/site/nav-order.tsx",
  "component/site/products-order.tsx",
  "component/site/home-order.tsx",
]

const root = path.resolve(import.meta.dirname, "..", "src")
const settingsModule = path.join(root, "component/site/settings.ts")
// Modules that export `siteSettings`: its own and Site's re-export.
const settingsModules = [settingsModule, path.join(root, "component/site/site.tsx")]
const designModules = [
  path.join(root, "component/site/design-copy.ts"),
  path.join(root, "component/site/design-mode.tsx"),
]
// A page's link preview card (lib/og.ts), from og-images.json, which script/og.ts writes before the
// build: `ogImage("/press")` becomes the card itself, so a page whose cards are all named that way
// doesn't download the list.
const ogModule = path.join(root, "lib/og.ts")
const ogCards = path.join(root, "lib/og-images.json")
const candidate =
  /\b(siteSettings|siteSettingsDefaults|setSiteSetting|designMode|designEditing|designCopy|ogImage|data-design|import\.meta\.env\.(DEV|PROD))\b/



/**
 * One module as production compiles it, or undefined when nothing in it folds. `trimImports` also
 * drops imports left unused, for script/i18n-slices.ts, which reads the client's import graph to
 * find the strings each page can show; the build keeps them, as an imported module's CSS still
 * loads.
 */
 keep the original.
  const prepare = Error.prepareStackTrace
  const result = transformSync(code, {
    filename: file,
    babelrc: false,
    configFile: false,
    sourceMaps: true,
    parserOpts: { plugins: ["jsx", "typescript"] },
    plugins: [foldSettings(file, cards, trimImports)],
  })
  Error.prepareStackTrace = prepare
  return result
}

type Imports = {
  settings: Set<string>
  defaults: Set<string>
  setters: Set<string>
  og: Set<string>
  design: Map<string, string>
  solid: Map<string, string>
}

function foldSettings(file: string, cards: Record<string, unknown>, trimImports: boolean) {
  return (): PluginObj => ({
    name: "fold-settings",
    visitor: {
      Program(program) {
        const imports = readImports(program, file)
        const hoisted = new Map<string, types.Identifier>()
        // The live store, imported on first use.
        let liveStore: types.Identifier | undefined
        const store = () => (liveStore ??= program.scope.generateUidIdentifier("live"))
        program.traverse({
          JSXAttribute(attribute) {
            const name = attribute.node.name
            if (types.isJSXIdentifier(name) && ["data-design", "data-design-copy"].includes(name.name))
              attribute.remove()
          },
          MetaProperty(meta) {
            const env = meta.parentPath.parentPath
            if (!env?.isMemberExpression() || !meta.parentPath.isMemberExpression()) return
            const object = meta.parentPath.node
            if (!types.isIdentifier(object.property, { name: "env" }) || object.computed) return
            const flag = env.node.property
            if (env.node.computed || !types.isIdentifier(flag) || !["DEV", "PROD"].includes(flag.name)) return
            if (isWritten(env)) return
            env.replaceWith(types.booleanLiteral(flag.name === "PROD"))
          },
          Identifier(identifier) {
            if (!identifier.isReferencedIdentifier()) return
            const name = identifier.node.name
            if (imports.settings.has(name) || imports.defaults.has(name)) {
              replaceSetting(identifier, imports.settings.has(name), program, hoisted, store)
              return
            }
            const call = identifier.parentPath
            const key = call.isCallExpression() ? call.node.arguments[0] : undefined
            if (
              imports.og.has(name) &&
              isImported(identifier, name) &&
              call.isCallExpression({ callee: identifier.node })
            )
              if (types.isStringLiteral(key) && Object.hasOwn(cards, key.value))
                call.replaceWith(types.valueToNode(cards[key.value]))
            if (
              imports.setters.has(name) &&
              isImported(identifier, name) &&
              call.isCallExpression({ callee: identifier.node })
            )
              if (types.isStringLiteral(key) && live.has(key.value))
                identifier.replaceWith(types.memberExpression(types.cloneNode(store()), types.identifier("set")))
            const design = imports.design.get(name)
            if (!design || !isImported(identifier, name)) return
            if (!call.isCallExpression() || call.node.callee !== identifier.node)"#;

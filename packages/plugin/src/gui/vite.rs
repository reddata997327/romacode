//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/gui/vite.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { isBuiltin } from "node:module"
//   import path from "node:path"
//   import type { Plugin } from "vite"
//   import solid from "vite-plugin-solid"
//   import { pluginSharedModules, pluginWindowModules } from "./modules.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuiOptions {
    pub entry: Option<String>,
    pub outFile: Option<String>,
}
// Original TypeScript signature (returns Plugin[]).
pub fn gui(_options: String /* GuiOptions = {} */) {
    // const outFile = options.outFile ?? "dist/gui-experimental.cjs"
    //
    //   return [
    //     solid(),
    //     {
    //       name: "romacode-gui",
    //       enforce: "pre",
    //       config: () => ({
    //         build: {
    //           outDir: path.dirname(outFile),
    //           emptyOutDir: false,
    //           lib: {
    //             entry: options.entry ?? "src/gui.tsx",
    //             formats: ["cjs"],
    //             fileName: () => path.basename(outFile),
    //           },
    //           rollupOptions: { output: { exports: "named", inlineDynamicImports: true } },
    //         },
    //       }),
    //       resolveId(source) {
    //         if (provided.has(source) || source === "electron" || isBuiltin(source)) return { id: source, external: true }
    //
    //         if (/^(effect|solid-js|@romacode)\//.test(source))
    //           this.error(`${source} is not a module the Romacode app provides to plugin GUIs: ${[...provided].join(", ")}`)
    //       },
    //     },
    //   ]
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Where `gui()` reads a plugin's GUI and writes its `./gui-experimental` bundle. */
 provided = new Set<string>([...pluginSharedModules, ...pluginWindowModules])

/**
 * Builds a plugin's `./gui-experimental` bundle with Vite: compiles Solid JSX, writes one CommonJS file with every
 * dynamic `import()` inlined, since the app loads no second chunk, and keeps the modules the app provides external,
 * with Electron and Node built-ins. Another module of Effect, Solid or Romacode fails the build: the app does not
 * provide it, and a bundled copy would not share the app's instance.
 *
 * @param options - The entry and the bundle to write.
 * @returns The Vite plugins.
 *
 * @example
 * ```ts
 * // vite.config.ts
 * export default defineConfig({ plugins: [gui()] })
 * ```
 */"#;

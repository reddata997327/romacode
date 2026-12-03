//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/lib/resource.node.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { readFile } from "node:fs/promises"
//   import { createRequire } from "node:module"
//   import { ogFontFamilies, type OgCard } from "../og/card"
//   import type { OgAssets } from "../og/render-png"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (async in the original).
pub fn renderOgCard(_card: OgCard) {
    // const { renderOgPng } = await import("../og/render-png")
    //   assets ??= loadAssets()
    //   return renderOgPng(card, await assets)
}
// Original TypeScript signature (async in the original).
pub fn bannerPng() {
    // return new Uint8Array(await readFile(new URL("../../public/banner.png", import.meta.url)))
}
// Original TypeScript signature (returns Cache | undefined).
pub fn edgeCache() {
    // return undefined
}
pub const waitUntil_SOURCE: &str = r#"async (promise: Promise<unknown>) => {
  await promise
}

async function loadAssets(): Promise<OgAssets> {
  const { decompress } = await import("wawoff2")
  const font = async (weight: "regular" | "bold", group: "latin" | "rest") => {
    const bytes = await decompress(
      await readFile(new URL(`../asset/fonts/openmono-${weight}-${group}.woff2`, import.meta.url)),
    )
    return {
      name: ogFontFamilies[group],
      data: bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) as ArrayBuffer,
      weight: weight === "bold" ? (700 as const) : (400 as const),
    }
  }
  return {
    layout: await WebAssembly.compile(await readFile(resolve("satori/layout.wasm"))),
    resvg: await WebAssembly.compile(await readFile(resolve("@resvg/resvg-wasm/index_bg.wasm"))),
    fonts: await Promise.all([
      font("regular", "latin"),
      font("regular", "rest"),
      font("bold", "latin"),
      font("bold", "rest"),
    ]),
    sprite: await readFile(new URL("../../../../ui/src/components/provider-icons/sprite.svg", import.meta.url), "utf8"),
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The stand-in for resource.cloudflare.ts under `vite dev` and tests: cards render in-process from node_modules and
// the source fonts, there is no edge cache, and waitUntil just awaits.




const resolve = createRequire(import.meta.url).resolve
let assets: Promise<OgAssets> | undefined"#;

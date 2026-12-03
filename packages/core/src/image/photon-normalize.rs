//! Rust counterpart of the TypeScript module `romacode/packages/core/src/image/photon-normalize.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import photonWasm from "#photon-wasm"
//   import path from "node:path"
//   import { fileURLToPath } from "node:url"
//   import type { FileSystem } from "../filesystem.js"
//   import type { Limits } from "../image.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::sync::OnceLock;

pub type Photon = String /* typeof import("@silvia-odwyer/photon-node") */; // original: type Photon = typeof import("@silvia-odwyer/photon-node")
pub type Content = String /* FileSystem.Content & { readonly encoding: "base64" } */; // original: type Content = FileSystem.Content & { readonly encoding: "base64" }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
    pub bytes: f64,
    pub maxWidth: f64,
    pub maxHeight: f64,
    pub maxBytes: f64,
}
pub type Result = String /* | { readonly _tag: "Unchanged" }
  | { readonly _tag: "Content" */; // original: type Result = | { readonly _tag: "Unchanged" }
  | { readonly _tag: "Content"
pub const available_SOURCE: &str = r#"photonWasm !== """#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (async in the original, returns Promise<Photon>).
pub fn load() {
    // if (!available) throw new Error("photon wasm is unavailable")
    //   ;(globalThis as typeof globalThis & { __ROMACODE_PHOTON_WASM_PATH?: string }).__ROMACODE_PHOTON_WASM_PATH =
    //     path.isAbsolute(photonWasm) ? photonWasm : fileURLToPath(new URL(photonWasm, import.meta.url))
    //   return await import("@silvia-odwyer/photon-node")
}
// Original TypeScript signature (returns Result).
pub fn normalize(_photon: Photon, _content: Content, _limits: String /* Readonly<Limits> */) {
    // let decoded: InstanceType<Photon["PhotonImage"]>
    //   try {
    //     decoded = photon.PhotonImage.new_from_byteslice(Buffer.from(content.content, "base64"))
    //   } catch {
    //     return { _tag: "DecodeError" }
    //   }
    //   try {
    //     const width = decoded.get_width()
    //     const height = decoded.get_height()
    //     const bytes = Buffer.byteLength(content.content, "utf-8")
    //     const sizeError: Result = {
    //       _tag: "SizeError",
    //       width,
    //       height,
    //       bytes,
    //       maxWidth: limits.maxWidth,
    //       maxHeight: limits.maxHeight,
    //       maxBytes: limits.maxBase64Bytes,
    //     }
    //     const fits = width <= limits.maxWidth && height <= limits.maxHeight && bytes <= limits.maxBase64Bytes
    //     const smallPng = bytes <= PNG_PASSTHROUGH_MAX_BASE64_BYTES || width * height <= SMALL_PNG_MAX_PIXELS
    //     if (fits && (!limits.autoResize || content.mime !== "image/png" || smallPng)) return { _tag: "Unchanged" }
    //     if (!limits.autoResize) return sizeError
    //     const transparent = content.mime !== "image/jpeg" && hasTransparency(decoded.get_raw_pixels(), width, height)
    //     // An image that already fits only changes when JPEG makes it smaller.
    //     if (fits) {
    //       if (transparent) return { _tag: "Unchanged" }
    //       const jpeg = decoded.get_bytes_jpeg(JPEG_QUALITIES[0]!)
    //       return base64Length(jpeg) < bytes
    //         ? {
    //             _tag: "Content",
    //             content: {
    //               ...content,
    //               content: Buffer.from(jpeg).toString("base64"),
    //               encoding: "base64",
    //               mime: "image/jpeg",
    //             },
    //           }
    //         : { _tag: "Unchanged" }
    //     }
    //     const scale = Math.min(1, limits.maxWidth / width, limits.maxHeight / height)
    //     const sizes = Array.from({ length: 32 }).reduce<Array<{ width: number; height: number }>>((acc) => {
    //       const previous = acc.at(-1) ?? {
    //         width: Math.max(1, Math.round(width * scale)),
    //         height: Math.max(1, Math.round(height * scale)),
    //       }
    //       const next =
    //         acc.length === 0
    //           ? previous
    //           : {
    //               width: previous.width === 1 ? 1 : Math.max(1, Math.floor(previous.width * 0.75)),
    //               height: previous.height === 1 ? 1 : Math.max(1, Math.floor(previous.height * 0.75)),
    //             }
    //       return acc.some((item) => item.width === next.width && item.height === next.height) ? acc : [...acc, next]
    //     }, [])
    //     for (const size of sizes) {
    //       const resized =
    //         size.width === width && size.height === height
    //           ? decoded
    //           : photon.resize(decoded, size.width, size.height, photon.SamplingFilter.Lanczos3)
    // // ... (truncated 25 lines)
}

// vendored from @silvia-odwyer/photon-node@0.3.4 patch
/// `globalThis.__ROMACODE_PHOTON_WASM_PATH` after the patch: the photon-node
/// glue loads its wasm artifact from this override when set (published by
/// `load()` from the resolved `#photon-wasm` path), so a compiled Bun binary
/// can point the package at its embedded asset instead of the package's
/// bundled copy.
static __ROMACODE_PHOTON_WASM_PATH: OnceLock<String> = OnceLock::new();

// vendored from @silvia-odwyer/photon-node@0.3.4 patch
/// Publishes the resolved artifact path for the patched glue: absolute
/// `#photon-wasm` paths are taken as given, relative ones resolve against
/// this module (the `fileURLToPath(new URL(...))` of `load()`); the empty
/// artifact (workerd) publishes nothing. Returns true on first publish.
fn publishPhotonWasmPathOverride(photonWasm: &str, moduleDir: &str) -> bool {
    if photonWasm.is_empty() {
        return false;
    }
    let resolved = if photonWasm.starts_with('/') {
        photonWasm.to_string()
    } else {
        format!("{moduleDir}/{photonWasm}")
    };
    __ROMACODE_PHOTON_WASM_PATH.set(resolved).is_ok()
}

// vendored from @silvia-odwyer/photon-node@0.3.4 patch
/// Patched glue artifact lookup (`photon_rs.js`): the
/// `__ROMACODE_PHOTON_WASM_PATH` override wins, otherwise the glue reads its
/// package-bundled `photon_rs_bg.wasm`.
fn photonGlueWasmPath(bundledPath: &str) -> String {
    match __ROMACODE_PHOTON_WASM_PATH.get() {
        Some(path) => path.clone(),
        None => bundledPath.to_string(),
    }
}

// vendored from @silvia-odwyer/photon-node@0.3.4 patch
/// Patched glue import binding: the wasm-bindgen callbacks are collected in
/// a dedicated `__wbindgen_placeholder__` namespace object instead of
/// `module.exports`, keeping the package's export surface limited to the
/// intended API (PhotonImage, resize, SamplingFilter, Rgba, ...).
#[derive(Debug, Clone, Default, PartialEq)]
struct PhotonWasmImports {
    /// `__wbindgen_placeholder__` callbacks (`__wbg_*`, `__wbindgen_*`).
    placeholder: Vec<(&'static str, String)>,
    /// Intended package exports; never receive wasm callbacks.
    exports: Vec<(&'static str, String)>,
}

impl PhotonWasmImports {
    /// The patched binding: wasm callbacks land on the placeholder namespace,
    /// never on the export object.
    fn bindPlaceholder(&mut self, name: &'static str, callback: &str) {
        self.placeholder.push((name, callback.to_string()));
    }
    /// The patched binding: intended exports keep the module surface clean.
    fn export(&mut self, name: &'static str, value: &str) {
        self.exports.push((name, value.to_string()));
    }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Plain data on purpose: this module runs on the server thread and inside the
// photon worker, and its results cross postMessage.

// Unchanged lets the worker skip copying the caller's base64 back.
 readonly content: Content }
  | { readonly _tag: "DecodeError" }
  | ({ readonly _tag: "SizeError" } & Size)

const PNG_PASSTHROUGH_MAX_BASE64_BYTES = 384 * 1024
const SMALL_PNG_MAX_PIXELS = 256 * 256
const JPEG_QUALITIES = [80, 70, 55, 40]

// A runtime without a photon wasm artifact (#photon-wasm resolves to the empty
// string on workerd) has no resizer, by declaration.


// Base64 uses four bytes per three input bytes, including padding.
const base64Length = (bytes: Uint8Array) => Math.ceil(bytes.length / 3) * 4

// Samples an evenly spaced grid of up to 64×64 pixels.
function hasTransparency(pixels: Uint8Array, width: number, height: number) {
  const columns = Math.min(64, width)
  const rows = Math.min(64, height)
  let transparent = 0
  for (let row = 0; row < rows; row++) {
    const y = Math.floor(((row + 0.5) * height) / rows)
    for (let column = 0; column < columns; column++) {
      const x = Math.floor(((column + 0.5) * width) / columns)
      if (pixels[(y * width + x) * 4 + 3]! < 250) transparent++
    }
  }
  return transparent / (columns * rows) > 0.05
}"#;

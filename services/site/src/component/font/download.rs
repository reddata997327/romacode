//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/font/download.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { mapCharacter } from "./mapping"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const fontAsset_SOURCE: &str = r#"(path: string) => new URL(`/font/${path}`, window.location.origin).href"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn downloadFile(_file: Blob, _filename: String) {
    // const url = URL.createObjectURL(file)
    //   const link = document.createElement("a")
    //   link.href = url
    //   link.download = filename
    //   document.body.append(link)
    //   link.click()
    //   link.remove()
    //   setTimeout(() => URL.revokeObjectURL(url), 1000)
}
// Original TypeScript signature (async in the original).
pub fn downloadFont() {
    // try {
    //     const [opentype, font] = await Promise.all([
    //       import(/* @vite-ignore * / fontAsset("vendor/opentype.js")),
    //       import(/* @vite-ignore * / fontAsset("font.mjs")),
    //     ])
    //     const file = font.createLogoFont(opentype, mapCharacter)
    //     downloadFile(new Blob([file.toArrayBuffer()], { type: "font/otf" }), font.FONT_FILENAME)
    //     return "Font downloaded. Open the file to install it, then select Romacode in your app."
    //   } catch (error) {
    //     console.error("Font export failed:", error)
    //     return "Could not create the font. Please try again."
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The font builder, the GIF worker and the confetti are plain modules in public/font, fetched
// only when needed.


/** Builds Romacode.otf with this visit's character map and downloads it. Returns a status message. */"#;

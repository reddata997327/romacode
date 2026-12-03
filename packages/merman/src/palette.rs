//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/palette.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { RGBA } from "@romatui/core"
//   import { blendColor } from "./core/color/style.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RomacodeDiagramPaletteInput {
    pub text: RGBA,
    pub subdued: RGBA,
    pub info: RGBA,
    pub success: RGBA,
    pub warning: RGBA,
    pub background: RGBA,
    pub accent: String /* { */,
    pub soft: RGBA,
    pub clear: RGBA,
}
pub type RomacodeDiagramPalette = String /* ReturnType<typeof createRomacodeDiagramPalette> */; // original: type RomacodeDiagramPalette = ReturnType<typeof createRomacodeDiagramPalette>
pub fn createRomacodeDiagramPalette(_input: RomacodeDiagramPaletteInput) {
    // const secondary = blendColor(input.text, input.subdued, 0.5)
    //   const muted = blendColor(input.text, input.subdued, 0.7)
    //   return {
    //     text: input.text,
    //     primary: input.text,
    //     secondary,
    //     muted,
    //     warning: input.info,
    //     background: input.background,
    //     request: input.success,
    //     response: input.warning,
    //     note: input.text,
    //     noteBackground: blendColor(input.background, input.subdued, 0.25),
    //     boxText: input.text,
    //     boxBorder: muted,
    //     line: input.subdued,
    //     labelBackground: RGBA.fromValues(input.text.r, input.text.g, input.text.b, 0.08),
    //     group: input.accent.soft,
    //     groupText: input.accent.soft,
    //     marker: secondary,
    //     noteBorder: input.accent.soft,
    //     noteText: input.accent.clear,
    //     noteConnector: input.accent.soft,
    //   }
}
pub fn resolveRomacodeDiagramPalette(_theme________readonly_text__________readonly_base__RGBA_______readonly_muted__RGBA_______readonly_feedback____________readonly_info____readonly_base__RGBA___________readonly_success____readonly_base__RGBA___________readonly_warning____readonly_base__RGBA_____________________readonly_background____readonly_base__RGBA_______readonly_categorical__readonly_Readonly_Record_200___300___700___800__RGBA________: String, _mode: String /* "dark" | "light" */) {
    // const accent = theme.categorical[3] ?? theme.categorical[0]!
    //   return createRomacodeDiagramPalette({
    //     text: theme.text.base,
    //     subdued: theme.text.muted,
    //     info: theme.text.feedback.info.base,
    //     success: theme.text.feedback.success.base,
    //     warning: theme.text.feedback.warning.base,
    //     background: theme.background.base,
    //     accent: {
    //       soft: accent[mode === "dark" ? 300 : 700],
    //       clear: accent[mode === "dark" ? 200 : 800],
    //     },
    //   })
}

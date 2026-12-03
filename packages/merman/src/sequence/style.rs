//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/sequence/style.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { RGBA } from "@romatui/core"
//   import {
//   import type { FadeStyle, LifelineRampStyle, SequenceCellStyle } from "./types.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SequenceStyleColors {
    pub participant: Option<RGBA>,
    pub lifeline: Option<RGBA>,
    pub group: Option<RGBA>,
    pub request: Option<RGBA>,
    pub response: Option<RGBA>,
    pub fragment: Option<RGBA>,
    pub fragmentLabelBg: Option<RGBA>,
    pub note: Option<RGBA>,
    pub noteBg: Option<RGBA>,
}
pub const SEQUENCE_FADE_STEPS_SOURCE: &str = r#"DIAGRAM_FADE_STEPS"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns Required<SequenceStyleColors> & Record<FadeStyle | LifelineRampStyle, RGBA>).
pub fn resolveSequenceStyleColors(_colors: String /* SequenceStyleColors = {} */) {
    // const participant = colors.participant ?? rgba(DEFAULT_THEME_RGB.participant)
    //   const lifeline = colors.lifeline ?? rgba(DEFAULT_THEME_RGB.lifeline)
    //   const request = colors.request ?? rgba(DEFAULT_THEME_RGB.request)
    //   const response = colors.response ?? rgba(DEFAULT_THEME_RGB.response)
    //   return {
    //     participant,
    //     lifeline,
    //     group: colors.group ?? rgba(DEFAULT_THEME_RGB.group),
    //     request,
    //     response,
    //     fragment: colors.fragment ?? rgba(DEFAULT_THEME_RGB.fragment),
    //     fragmentLabelBg: colors.fragmentLabelBg ?? rgba(DEFAULT_THEME_RGB.fragmentLabelBg),
    //     note: colors.note ?? rgba(DEFAULT_THEME_RGB.noteFg),
    //     noteBg: colors.noteBg ?? rgba(DEFAULT_THEME_RGB.noteBg),
    //     ...createColorRampTheme(numberedStyleKeys("requestFade", SEQUENCE_FADE_STEPS), lifeline, request),
    //     ...createColorRampTheme(numberedStyleKeys("responseFade", SEQUENCE_FADE_STEPS), lifeline, response),
    //     ...createColorRampTheme(LIFELINE_RAMP_STYLES, participant, lifeline),
    //   }
}
// Original TypeScript signature (returns RGBA | undefined).
pub fn sequenceStyleColor(_style: SequenceCellStyle, _colors: String /* Required<SequenceStyleColors> & Record<FadeStyle | LifelineRampStyle */, _RGBA_: String) {
    // if (style === "noteBadge") return colors.note
    //   if (style === "fragmentLabel") return colors.fragment
    //   return style ? colors[style] : undefined
}
// Original TypeScript signature (returns RGBA | undefined).
pub fn sequenceStyleBackgroundColor(_style: SequenceCellStyle, _colors: String /* Required<SequenceStyleColors> */) {
    // if (style === "note" || style === "noteBadge") return colors.noteBg
    //   if (style === "fragmentLabel") return colors.fragmentLabelBg
    //   return undefined
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const LIFELINE_RAMP_STYLES = [
  "lifelineRamp1",
  "lifelineRamp2",
  "lifelineRamp3",
] as const satisfies readonly LifelineRampStyle[]

const DEFAULT_THEME_RGB = {
  participant: [228, 239, 232],
  lifeline: [111, 138, 126],
  group: [76, 99, 89],
  request: [134, 225, 200],
  response: [230, 177, 126],
  fragment: [154, 184, 169],
  fragmentLabelBg: [28, 43, 36],
  noteFg: [215, 229, 221],
  noteBg: [36, 56, 47],
} as const satisfies Record<string, DiagramRgb>"#;

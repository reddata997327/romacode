//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/gantt/style.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { RGBA } from "@romatui/core"
//   import { blendColor, rgba, type DiagramRgb } from "../core/color/style.js"
//   import type { GanttBaseCellStyle, GanttCellStyle } from "./types.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type GanttStyleColors = String /* Required<Record<GanttCellStyle, RGBA>> */; // original: type GanttStyleColors = Required<Record<GanttCellStyle, RGBA>>
// Original TypeScript signature (returns GanttStyleColors).
pub fn resolveGanttStyleColors(_colors: String /* Partial<Record<GanttBaseCellStyle | "background" */, _RGBA___undefined_______: String) {
    // const axis = colors.axis ?? rgba(DEFAULT_THEME_RGB.axis)
    //   const background = colors.background ?? rgba([13, 17, 23])
    //   return {
    //     title: colors.title ?? rgba(DEFAULT_THEME_RGB.title),
    //     axis,
    //     section: colors.section ?? rgba(DEFAULT_THEME_RGB.section),
    //     task: colors.task ?? rgba(DEFAULT_THEME_RGB.task),
    //     active: colors.active ?? rgba(DEFAULT_THEME_RGB.active),
    //     critical: colors.critical ?? rgba(DEFAULT_THEME_RGB.critical),
    //     done: colors.done ?? rgba(DEFAULT_THEME_RGB.done),
    //     milestone: colors.milestone ?? rgba(DEFAULT_THEME_RGB.milestone),
    //     trackMedium: blendColor(axis, background, 0.35),
    //     trackDim: blendColor(axis, background, 0.55),
    //     trackFaint: blendColor(axis, background, 0.72),
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const DEFAULT_THEME_RGB = {
  title: [228, 239, 232],
  axis: [111, 138, 126],
  section: [154, 184, 169],
  task: [134, 225, 200],
  active: [134, 225, 200],
  critical: [230, 177, 126],
  done: [111, 138, 126],
  milestone: [198, 160, 246],
} as const satisfies Record<GanttBaseCellStyle, DiagramRgb>"#;

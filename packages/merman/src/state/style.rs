//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/state/style.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { RGBA } from "@romatui/core"
//   import { createColorRampTheme, numberedStyleKeys, rgba, type DiagramRgb } from "../core/color/style.js"
//   import type { BaseStateCellStyle, NoteConnectorRampStyle, StateCellStyle, StateDepartureRampStyle } from "./types.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const NOTE_CONNECTOR_RAMP_STYLES_SOURCE: &str = r#"numberedStyleKeys(
  "noteConnectorRamp",
  STATE_RAMP_STEPS,
) satisfies readonly NoteConnectorRampStyle[]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const STATE_DEPARTURE_RAMP_STYLES_SOURCE: &str = r#"numberedStyleKeys(
  "stateDepartureRamp",
  STATE_RAMP_STEPS,
) satisfies readonly StateDepartureRampStyle[]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type StateStyleColors = String /* Required<Record<StateCellStyle, RGBA>> */; // original: type StateStyleColors = Required<Record<StateCellStyle, RGBA>>
// Original TypeScript signature (returns StateStyleColors).
pub fn resolveStateStyleColors(_colors: String /* Partial<Record<BaseStateCellStyle */, _RGBA___undefined_______: String) {
    // const resolved = {
    //     state: colors.state ?? rgba(DEFAULT_THEME_RGB.state),
    //     stateBorder: colors.stateBorder ?? colors.state ?? rgba(DEFAULT_THEME_RGB.stateBorder),
    //     composite: colors.composite ?? rgba(DEFAULT_THEME_RGB.composite),
    //     compositeLabel: colors.compositeLabel ?? colors.composite ?? rgba(DEFAULT_THEME_RGB.compositeLabel),
    //     transition: colors.transition ?? rgba(DEFAULT_THEME_RGB.transition),
    //     label: colors.label ?? rgba(DEFAULT_THEME_RGB.label),
    //     noteBorder: colors.noteBorder ?? rgba(DEFAULT_THEME_RGB.noteBorder),
    //     noteText: colors.noteText ?? rgba(DEFAULT_THEME_RGB.noteText),
    //     noteConnector: colors.noteConnector ?? rgba(DEFAULT_THEME_RGB.noteConnector),
    //     start: colors.start ?? rgba(DEFAULT_THEME_RGB.start),
    //     end: colors.end ?? rgba(DEFAULT_THEME_RGB.end),
    //     choice: colors.choice ?? rgba(DEFAULT_THEME_RGB.choice),
    //   }
    //   return {
    //     ...resolved,
    //     ...createColorRampTheme(NOTE_CONNECTOR_RAMP_STYLES, resolved.noteConnector, resolved.noteBorder),
    //     ...createColorRampTheme(STATE_DEPARTURE_RAMP_STYLES, resolved.stateBorder, resolved.transition),
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const DEFAULT_THEME_RGB = {
  state: [228, 239, 232],
  stateBorder: [228, 239, 232],
  composite: [111, 138, 126],
  compositeLabel: [111, 138, 126],
  transition: [134, 225, 200],
  label: [134, 225, 200],
  noteBorder: [141, 169, 155],
  noteText: [215, 229, 221],
  noteConnector: [141, 169, 155],
  start: [134, 225, 200],
  end: [230, 177, 126],
  choice: [134, 225, 200],
} as const satisfies Record<BaseStateCellStyle, DiagramRgb>
const STATE_RAMP_STEPS = [1, 2, 3] as const"#;

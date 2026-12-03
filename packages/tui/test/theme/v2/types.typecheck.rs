//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/theme/v2/types.typecheck.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { selectTheme } from "@romacode/theme/tui"
//   import type { BackgroundDefinition, TextDefinition, ThemeDefinition, ThemeDocument } from "@romacode/theme/tui"
//   import { getRomacodeClassicTheme } from "../../../src/theme"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const document_SOURCE: &str = r#"{
  base: getRomacodeClassicTheme().base,
  light: { hue: definition.hue },
  dark: definition,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const lightOnly_SOURCE: &str = r#"{ base: getRomacodeClassicTheme().base, light: { hue: definition.hue } }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const darkOnly_SOURCE: &str = r#"{ base: getRomacodeClassicTheme().base, dark: definition }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const empty_SOURCE: &str = r#"{}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const partial_SOURCE: &str = r#"{ base: { text, background }, light: { hue: definition.hue } }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const text = {
  base: "$hue.neutral.900",
  muted: "$hue.neutral.600",
  action: {
    primary: {
      base: "$hue.neutral.100",
      $hovered: "$hue.neutral.200",
      $pressed: "$hue.neutral.300",
    },
    destructive: { base: "$hue.red.100", $disabled: "$hue.neutral.500" },
  },
  formfield: { base: "$hue.neutral.600", $selected: "$hue.neutral.100" },
  feedback: {
    error: { base: "$hue.red.700", muted: "$hue.red.600" },
  },
} satisfies TextDefinition

const background = {
  base: "$hue.neutral.100",
  raised: { base: "$hue.neutral.200", high: "$hue.neutral.300", max: "$hue.neutral.400" },
  action: {
    primary: {
      base: "$hue.interactive.600",
      $hovered: "$hue.interactive.700",
      $pressed: "$hue.interactive.800",
      $selected: "$hue.interactive.700",
    },
    destructive: { base: "$hue.red.600" },
  },
  formfield: {
    base: "$hue.neutral.100",
    $hovered: "$hue.neutral.200",
    $selected: "$hue.interactive.600",
  },
  feedback: { error: { base: "$hue.red.100" } },
} satisfies BackgroundDefinition

const definition = {
  ...selectTheme(getRomacodeClassicTheme(), "light"),
  "@dialog": { background: { base: "$background.raised.base" } },
} satisfies ThemeDefinition

// @ts-expect-error A theme document must provide at least one mode.
// @ts-expect-error A base mode must be complete; partial tokens are only valid under @dialog."#;

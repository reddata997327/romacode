//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/theme/v1.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ThemeV1Json } from "@romacode/theme/tui/v1"
//   import aura from "./assets/aura.json" with { type: "json" }
//   import ayu from "./assets/ayu.json" with { type: "json" }
//   import carbonfox from "./assets/carbonfox.json" with { type: "json" }
//   import catppuccinFrappe from "./assets/catppuccin-frappe.json" with { type: "json" }
//   import catppuccinMacchiato from "./assets/catppuccin-macchiato.json" with { type: "json" }
//   import catppuccin from "./assets/catppuccin.json" with { type: "json" }
//   import cobalt2 from "./assets/cobalt2.json" with { type: "json" }
//   import cursor from "./assets/cursor.json" with { type: "json" }
//   import dracula from "./assets/dracula.json" with { type: "json" }
//   import everforest from "./assets/everforest.json" with { type: "json" }
//   import flexoki from "./assets/flexoki.json" with { type: "json" }
//   import github from "./assets/github.json" with { type: "json" }
//   import gruvbox from "./assets/gruvbox.json" with { type: "json" }
//   import kanagawa from "./assets/kanagawa.json" with { type: "json" }
//   import lucentOrng from "./assets/lucent-orng.json" with { type: "json" }
//   import material from "./assets/material.json" with { type: "json" }
//   import matrix from "./assets/matrix.json" with { type: "json" }
//   import mercury from "./assets/mercury.json" with { type: "json" }
//   import monokai from "./assets/monokai.json" with { type: "json" }
//   import nightowl from "./assets/nightowl.json" with { type: "json" }
//   import nord from "./assets/nord.json" with { type: "json" }
//   import onedark from "./assets/one-dark.json" with { type: "json" }
//   import orng from "./assets/orng.json" with { type: "json" }

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DEFAULT_THEMES_SOURCE: &str = r#"{
  aura,
  ayu,
  catppuccin,
  ["catppuccin-frappe"]: catppuccinFrappe,
  ["catppuccin-macchiato"]: catppuccinMacchiato,
  cobalt2,
  cursor,
  dracula,
  everforest,
  flexoki,
  github,
  gruvbox,
  kanagawa,
  material,
  matrix,
  mercury,
  monokai,
  nightowl,
  nord,
  ["one-dark"]: onedark,
  ["osaka-jade"]: osakaJade,
  orng,
  ["lucent-orng"]: lucentOrng,
  palenight,
  rosepine,
  solarized,
  synthwave84,
  tokyonight,
  vesper,
  vercel,
  zenburn,
  carbonfox,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

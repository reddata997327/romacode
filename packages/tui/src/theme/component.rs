//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/theme/component.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { RGBA } from "@opentui/core"
//   import type { Accessor } from "solid-js"
//   import type { ResolvedTheme, SurfaceName } from "@romacode/theme/tui"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// (translation of export `createComponentTheme` fell back to source preservation: ' ')
pub const CREATECOMPONENTTHEME_ORIGINAL: &str = r#"export function createComponentTheme(
  view: Accessor<ResolvedTheme>,
  // Shared across a theme's surface views so `surface()` stays absolute at the wrapper level too.
  surfaces = new Map<SurfaceName, ComponentTheme>(),
): ComponentTheme {
  return {
    get hue() {
      return view().hue
    },
    get categorical() {
      return view().categorical
    },
    get text() {
      return view().text
    },
    get background() {
 "#;
pub type ComponentTheme = ResolvedTheme; // original: type ComponentTheme = ResolvedTheme

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"return view().background
    },
    get border() {
      return view().border
    },
    get scrollbar() {
      return view().scrollbar
    },
    get diff() {
      return view().diff
    },
    get find() {
      return view().find
    },
    get syntax() {
      return view().syntax
    },
    get markdown() {
      return view().markdown
    },
    source: (color: RGBA) => view().source(color),
    increase: (color: RGBA, amount = 1) => view().increase(color, amount),
    decrease: (color: RGBA, amount = 1) => view().decrease(color, amount),
    surface(name: SurfaceName) {
      const cached = surfaces.get(name)
      if (cached) return cached
      const created = createComponentTheme(() => view().surface(name), surfaces)
      surfaces.set(name, created)
      return created
    },
  }
}"#;

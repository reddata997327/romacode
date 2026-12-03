//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/gitgraph/style.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { RGBA } from "@romatui/core"
//   import { rgba, type DiagramRgb } from "../core/color/style.js"
//   import type { GitGraphCellStyle } from "./types.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type GitGraphStyleColors = String /* Required<Record<GitGraphCellStyle, RGBA>> */; // original: type GitGraphStyleColors = Required<Record<GitGraphCellStyle, RGBA>>
// Original TypeScript signature (returns GitGraphStyleColors).
pub fn resolveGitGraphStyleColors(_colors: String /* Partial<Record<"primary" | "secondary" | "muted" | "warning" | "text" */, _RGBA___undefined_______: String) {
    // const rail = colors.muted ?? rgba([111, 138, 126])
    //   return {
    //     branch0: rail,
    //     branch1: rail,
    //     branch2: rail,
    //     branch3: rail,
    //     branch4: rail,
    //     branch5: rail,
    //     branch6: rail,
    //     branch7: rail,
    //     commit: colors.primary ?? rgba(BRANCH_RGB[0]),
    //     merge: colors.secondary ?? rgba(BRANCH_RGB[2]),
    //     highlight: colors.warning ?? rgba(BRANCH_RGB[1]),
    //     reverse: colors.warning ?? rgba(BRANCH_RGB[5]),
    //     label: colors.text ?? rgba([228, 239, 232]),
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const BRANCH_RGB = [
  [134, 225, 200],
  [230, 177, 126],
  [154, 184, 169],
  [198, 160, 246],
  [126, 189, 230],
  [225, 134, 166],
  [190, 210, 120],
  [180, 180, 210],
] as const satisfies readonly DiagramRgb[]"#;

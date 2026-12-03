//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/gantt/render-grid.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { StyledText } from "@opentui/core"
//   import type { DiagramCanvas } from "../core/canvas.js"
//   import { renderDiagramGridStyledText } from "../core/render-grid.js"
//   import type { GanttStyleColors } from "./style.js"
//   import type { GanttCellStyle } from "./types.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type GanttGrid = String /* DiagramCanvas<GanttCellStyle> */; // original: type GanttGrid = DiagramCanvas<GanttCellStyle>
// Original TypeScript signature (returns string).
pub fn renderGanttGridText(_grid: GanttGrid) {
    // return grid.toString({ trimBottom: true })
}
// Original TypeScript signature (returns StyledText).
pub fn renderGanttGridStyledText(_grid: GanttGrid, _colors: GanttStyleColors) {
    // return renderDiagramGridStyledText(grid, (run) => (run.style ? colors[run.style] : undefined), undefined, {
    //     trimBottom: true,
    //   })
}

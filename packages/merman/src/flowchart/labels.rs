//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/flowchart/labels.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { measureDiagramLabelWidth, padDiagramLabelLine, splitDiagramLines } from "../core/text.js"
//   import type { FlowchartEdgeRoute, FlowchartPoint } from "./types.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FlowchartEdgeLabelLayout {
    pub lines: Vec<String>,
    pub point: FlowchartPoint,
    pub width: f64,
    pub height: f64,
}
// Original TypeScript signature (returns string).
pub fn flowchartLabelText(_label: String) {
    // return padDiagramLabelLine(label)
}
// Original TypeScript signature (returns number).
pub fn flowchartLabelWidth(_label: String, _measure: String /* (text: string) => number */) {
    // return measureDiagramLabelWidth(label, measure)
}
// Original TypeScript signature (returns number).
pub fn flowchartHorizontalLabelRankGap(_labelWidth: f64) {
    // return minimumInlineLabelLength(labelWidth) + LABEL_BUS_CLEARANCE + 1
}
// Original TypeScript signature (returns number).
pub fn flowchartVerticalBranchLabelGap(_labelWidth: f64) {
    // return minimumInlineLabelLength(labelWidth) + LABEL_BUS_CLEARANCE + LABEL_NODE_CLEARANCE
}
// Original TypeScript signature (returns FlowchartEdgeLabelLayout).
pub fn flowchartEdgeLabelLayout(_points: Vec<String /* readonly FlowchartPoint */>, _label: String, _measure: String /* (text: string) => number */, _preferredAxis: String /* DiagramSegment["axis"] */, _preferredSegment: f64) {
    // const lines = splitDiagramLines(label).map(flowchartLabelText)
    //   const width = flowchartLabelWidth(label, measure)
    //   const height = lines.length
    //   return {
    //     lines,
    //     point: flowchartLabelPoint(points, width, height, preferredAxis, preferredSegment),
    //     width,
    //     height,
    //   }
}
// Original TypeScript signature (returns FlowchartEdgeLabelLayout).
pub fn flowchartRouteLabelLayout(_route: String /* Pick<FlowchartEdgeRoute */, __edge_____points_____labelAxis_____labelPoint__: String, _measure: String /* (text: string) => number */) {
    // const lines = splitDiagramLines(route.edge.label).map(flowchartLabelText)
    //   const width = flowchartLabelWidth(route.edge.label, measure)
    //   const height = lines.length
    //   return {
    //     lines,
    //     point: route.labelPoint ?? flowchartLabelPoint(route.points, width, height, route.labelAxis),
    //     width,
    //     height,
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const LABEL_BUS_CLEARANCE = 3
const LABEL_NODE_CLEARANCE = 2
const LABEL_LINE_CLEARANCE = 2
const LABEL_TERMINAL_CLEARANCE = 1







function minimumInlineLabelLength(labelWidth: number): number {
  return labelWidth + LABEL_LINE_CLEARANCE * 2 - 1
}





function inlineLabelSlot(segment: DiagramSegment, labelWidth: number): { x: number; fits: boolean } {
  const slot = insetSpan(segmentSpan(segment), LABEL_LINE_CLEARANCE)
  return { x: centeredSpanStart(slot, labelWidth), fits: spanCapacity(slot) >= labelWidth }
}

function segmentLabelPoint(segment: DiagramSegment, labelWidth: number, labelHeight: number): FlowchartPoint {
  if (segment.axis === "x") {
    const slot = inlineLabelSlot(segment, labelWidth)
    if (labelHeight === 1 && slot.fits) return point(slot.x, segment.from.y)

    if (labelHeight > 1) {
      return shiftPoint(point(slot.x, segment.from.y), "up", labelHeight)
    }

    return clampPoint(shiftPoint(shiftPoint(segment.from, segment.direction, LABEL_LINE_CLEARANCE), "up", labelHeight))
  }

  const slot = insetSpan(segmentSpan(segment), LABEL_TERMINAL_CLEARANCE)
  if (spanCapacity(slot) >= labelHeight) {
    return clampPoint(point(segment.from.x + 1, centeredSpanStart(slot, labelHeight)))
  }

  const center = shiftPoint(pointOnSegment(segment, midpoint(segmentSpan(segment))), "right")
  return clampPoint(shiftPoint(center, "up", Math.floor((labelHeight - 1) / 2)))
}

function bestLabelSegment(
  points: readonly FlowchartPoint[],
  labelWidth: number,
  preferredAxis?: DiagramSegment["axis"],
  preferredSegment?: number,
): DiagramSegment | undefined {
  const segments = points.slice(1).flatMap((to, index) => {
    const segment = segmentBetween(points[index]!, to)
    return segment ? [segment] : []
  })
  if (preferredSegment !== undefined && segments[preferredSegment]) return segments[preferredSegment]
  const preferred = preferredAxis ? segments.find((segment) => segment.axis === preferredAxis) : undefined
  if (preferred) return preferred

  let roomyHorizontal: DiagramSegment | undefined
  let verticalBus: DiagramSegment | undefined
  let longest: DiagramSegment | undefined

  for (const segment of segments) {
    if (!roomyHorizontal && segment.axis === "x" && inlineLabelSlot(segment, labelWidth).fits) roomyHorizontal = segment
    if (!verticalBus && segment.axis === "y") verticalBus = segment
    if (!longest || segment.length > longest.length) longest = segment
  }

  return roomyHorizontal ?? verticalBus ?? longest
}

function flowchartLabelPoint(
  points: readonly FlowchartPoint[],
  labelWidth: number,
  labelHeight: number,
  preferredAxis?: DiagramSegment["axis"],
  preferredSegment?: number,
): FlowchartPoint {
  const segment = bestLabelSegment(points, labelWidth, preferredAxis, preferredSegment)
  return segment ? segmentLabelPoint(segment, labelWidth, labelHeight) : (points[0] ?? point(0, 0))
}"#;

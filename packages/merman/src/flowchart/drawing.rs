//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/flowchart/drawing.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { BorderChars, TextAttributes, type BorderCharacters, type BorderStyle } from "@romatui/core"
//   import { walkOrthogonalSegment, type DiagramDirection } from "../core/geometry.js"
//   import { DiagramCanvas, type DiagramCanvasCell } from "../core/canvas.js"
//   import { DIAGRAM_LABEL_PADDING_X, parseDiagramTextLines } from "../core/text.js"
//   import type { DiagramTextRun } from "../core/text-lines.js"
//   import {
//   import { layoutFlowchartDiagram, visualLength } from "./layout.js"
//   import { flowchartRouteLabelLayout } from "./labels.js"
//   import type { FlowchartDiagramRenderOptions } from "./options.js"
//   import { flowchartDirectionBetween, flowchartSourceConnector } from "./routing.js"
//   import {
//   import type {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DEFAULT_BORDER_STYLE_SOURCE: &str = r#""rounded" satisfies BorderStyle"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns FlowchartGrid).
pub fn drawFlowchartDiagramGrid(_diagram: FlowchartDiagram, _options: String /* FlowchartDiagramRenderOptions = {} */) {
    // const borderStyle = options.borderStyle ?? DEFAULT_BORDER_STYLE
    //   const layout = layoutFlowchartDiagram(diagram, options)
    //   const { bounds, routes, subgraphBounds, width, height } = layout
    //   diagram = layout.diagram
    //   const grid = new DiagramCanvas<FlowchartCellStyle, FlowchartCellMetadata>(width, height, {
    //     mergeCell: mergeFlowchartCell,
    //   })
    //   for (const subgraph of diagram.subgraphs ?? []) {
    //     const bound = subgraphBounds.get(subgraph.id)
    //     if (bound) drawSubgraphFrame(grid, bound, borderStyle)
    //   }
    //   for (const route of routes) drawRoutedEdge(grid, route)
    //   for (const node of diagram.nodes) {
    //     const bound = bounds.get(node.id)
    //     if (bound) drawNode(grid, node, bound, borderStyle)
    //   }
    //   const endpoints = new Map<string, FlowchartEndpointBounds>([...subgraphBounds, ...bounds])
    //   drawSourceConnectors(grid, diagram, endpoints, routes)
    //   for (const subgraph of diagram.subgraphs ?? []) {
    //     const bound = subgraphBounds.get(subgraph.id)
    //     if (bound) drawSubgraphLabel(grid, bound)
    //   }
    //
    //   return grid
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function mergeFlowchartCell(
  existing: DiagramCanvasCell<FlowchartCellStyle>,
  incoming: DiagramCanvasCell<FlowchartCellStyle>,
): DiagramCanvasCell<FlowchartCellStyle> {
  if (incoming.style !== "edge") return incoming
  if (existing.style === "label") return existing
  if (incoming.char === " ") return existing
  if (existing.style !== "edge" || existing.char === " ") return incoming
  if (DIAGRAM_ARROW_HEADS.has(existing.char)) return existing
  if (DIAGRAM_ARROW_HEADS.has(incoming.char)) return incoming

  return {
    ...incoming,
    char: mergeDiagramLineGlyph(existing.char, incoming.char, "rounded") ?? incoming.char,
  } as DiagramCanvasCell<FlowchartCellStyle>
}

function setRichText(
  grid: FlowchartGrid,
  x: number,
  y: number,
  runs: readonly DiagramTextRun[],
  style: FlowchartCellStyle,
): number {
  let offset = 0
  for (const run of runs) {
    const attributes = (run.italic ? TextAttributes.ITALIC : 0) | (run.bold ? TextAttributes.BOLD : 0)
    grid.setText(x + offset, y, run.text, style, attributes ? { attributes } : undefined)
    offset += visualLength(run.text)
  }
  return offset
}

function drawNode(
  grid: FlowchartGrid,
  node: FlowchartNode,
  bounds: FlowchartNodeBounds,
  borderStyle: BorderStyle,
): void {
  const chars = BorderChars[borderStyle]
  const style: FlowchartCellStyle = node.shape === "database" ? "database" : "node"
  const border: FlowchartCellStyle = node.shape === "database" ? "databaseBorder" : "nodeBorder"

  if (node.shape === "decision") {
    drawDiagramDiamond(
      bounds,
      (x, y, char) => grid.setCell(x, y, char, border),
      diagramDiamondCharactersFromBorder(chars),
    )
  } else if (node.shape === "subroutine") {
    fillDiagramFrameInterior(bounds, (x, y) => grid.setCell(x, y, " ", style))
    drawSubroutineNode(grid, bounds, chars, border)
  } else if (node.shape === "database") {
    fillDiagramFrameInterior(bounds, (x, y) => grid.setCell(x, y, " ", style))
    drawDatabaseNode(grid, bounds, chars, border)
  } else {
    fillDiagramFrameInterior(bounds, (x, y) => grid.setCell(x, y, " ", style))
    drawDiagramFrame(bounds, chars, (x, y, char) => grid.setCell(x, y, char, border))
  }

  const textTop =
    node.shape === "decision"
      ? bounds.top + Math.floor((bounds.height - bounds.lines.length) / 2)
      : node.shape === "database"
        ? bounds.top + 2
        : bounds.top + 1
  const lines = parseDiagramTextLines(node.label)
  for (const [index, line] of bounds.lines.entries()) {
    const lineX =
      node.shape === "subroutine"
        ? bounds.left + 3
        : bounds.left + Math.max(1, Math.floor((bounds.width - visualLength(line)) / 2))
    setRichText(grid, lineX, textTop + index, lines[index]!.runs, style)
  }
}

function drawSubroutineNode(
  grid: FlowchartGrid,
  bounds: FlowchartNodeBounds,
  chars: BorderCharacters,
  style: FlowchartCellStyle,
): void {
  drawDiagramFrame(bounds, chars, (x, y, char) => grid.setCell(x, y, char, style))
  const leftRailX = bounds.left + 2
  const rightRailX = bounds.left + bounds.width - 3
  grid.setCell(leftRailX, bounds.top, chars.topT, style)
  grid.setCell(rightRailX, bounds.top, chars.topT, style)
  grid.setCell(leftRailX, bounds.top + bounds.height - 1, chars.bottomT, style)
  grid.setCell(rightRailX, bounds.top + bounds.height - 1, chars.bottomT, style)
  for (let y = bounds.top + 1; y < bounds.top + bounds.height - 1; y++) {
    grid.setCell(leftRailX, y, chars.vertical, style)
    grid.setCell(rightRailX, y, chars.vertical, style)
  }
}

function drawDatabaseNode(
  grid: FlowchartGrid,
  bounds: FlowchartNodeBounds,
  chars: BorderCharacters,
  style: FlowchartCellStyle,
): void {
  drawDiagramFrame(bounds, chars, (x, y, char) => grid.setCell(x, y, char, style))
  const topRailY = bounds.top + 1
  const bottomRailY = bounds.top + bounds.height - 2
  for (const y of [topRailY, bottomRailY]) {
    grid.setCell(bounds.left, y, chars.leftT, style)
    grid.setCell(bounds.left + bounds.width - 1, y, chars.rightT, style)
    for (let x = bounds.left + 1; x < bounds.left + bounds.width - 1; x++) {
      grid.setCell(x, y, chars.horizontal, style)
    }
  }
}

function drawSubgraphFrame(grid: FlowchartGrid, bounds: FlowchartSubgraphBounds, borderStyle: BorderStyle): void {
  const chars = BorderChars[borderStyle]
  drawDiagramFrame(bounds, chars, (x, y, char) => grid.setCell(x, y, char, "group"))
}

function drawSubgraphLabel(grid: FlowchartGrid, bounds: FlowchartSubgraphBounds): void {
  if (bounds.label) {
    const lines = parseDiagramTextLines(bounds.label)
    const labelY = bounds.labelSide === "top" ? bounds.top : bounds.top + bounds.height - lines.length
    for (const [index, line] of lines.entries()) {
      grid.setText(bounds.left + 2, labelY + index, " ", "groupLabel")
      const width = setRichText(grid, bounds.left + 3, labelY + index, line.runs, "groupLabel")
      grid.setText(bounds.left + width + 3, labelY + index, " ", "groupLabel")
    }
  }
}

function drawEdgeLabel(grid: FlowchartGrid, route: FlowchartEdgeRoute, style: FlowchartCellStyle): void {
  const label = flowchartRouteLabelLayout(route, visualLength)
  const padding = " ".repeat(DIAGRAM_LABEL_PADDING_X)
  for (const [index, line] of parseDiagramTextLines(route.edge.label).entries()) {
    grid.setText(label.point.x, label.point.y + index, padding, style)
    const width = setRichText(grid, label.point.x + DIAGRAM_LABEL_PADDING_X, label.point.y + index, line.runs, style)
    grid.setText(label.point.x + width + DIAGRAM_LABEL_PADDING_X, label.point.y + index, padding, style)
  }
}

function drawRoutedEdge(grid: FlowchartGrid, route: FlowchartEdgeRoute): void {
  const { edge, points } = route
  if (points.length < 2) return
  const style: FlowchartCellStyle = "edge"

  drawOrthogonalPath(points, (x, y, char) => grid.setCell(x, y, char, style), {
    cornerStyle: "rounded",
    lineStyle: edge.style === "thick" ? "heavy" : "single",
  })
  if (edge.arrowhead !== false) {
    "#;

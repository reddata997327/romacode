//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/flowchart/flowchart.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { parseColor, TextAttributes } from "@opentui/core"
//   import stringWidth from "string-width"
//   import { diagramArrowHeadBetween } from "../core/drawing.js"
//   import { orthogonalPathPoints } from "../core/geometry.js"
//   import { expectDiagram } from "../test/diagram.js"
//   import { deploymentArchitectureSource } from "../test/layout-audit/fixtures.js"
//   import { drawFlowchartDiagramGrid as drawParsedFlowchartDiagramGrid } from "./drawing.js"
//   import {
//   import { flowchartEdgeLabelLayout, flowchartRouteLabelLayout } from "./labels.js"
//   import { parseMermaidFlowchartDiagram } from "./parser.js"
//   import { renderFlowchartDiagram } from "./render.js"
//   import { flowchartSourceConnector } from "./routing.js"
//   import { renderGridStyledText, resolveFlowchartStyleColors } from "./style.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function drawFlowchartDiagramGrid(content: string, options?: Parameters<typeof drawParsedFlowchartDiagramGrid>[1]) {
  return drawParsedFlowchartDiagramGrid(parseMermaidFlowchartDiagram(content), options)
}

function layoutFlowchartDiagram(content: string, options?: Parameters<typeof layoutParsedFlowchartDiagram>[1]) {
  return layoutParsedFlowchartDiagram(parseMermaidFlowchartDiagram(content), options)
}

test("separates subgraph labels from their frame style", () => {
  const grid = drawFlowchartDiagramGrid(`flowchart LR
  subgraph Group
    A[Node]
  end`)
  const styles = grid.rows.flatMap((row) => row.map((cell) => cell.style))

  expect(styles).toContain("group")
  expect(styles).toContain("groupLabel")
})

test("keeps every branch connected at a shared source junction", () => {
  const source = `flowchart TB
  A --> B
  A --> C`
  const layout = layoutFlowchartDiagram(source, { compact: true })
  const grid = drawFlowchartDiagramGrid(source, { compact: true })
  const sourcePoint = layout.routes[0]!.points[0]!

  expect(layout.routes[1]!.points[0]).toEqual(sourcePoint)
  expect(grid.getCell(sourcePoint.x, sourcePoint.y)?.char).toBe("┴")
})

function routeRunsAlongHorizontalBorder(
  route: { points: readonly { x: number; y: number }[] },
  bounds: { left: number; top: number; width: number; height: number },
): boolean {
  const borderYs = new Set([bounds.top, bounds.top + bounds.height - 1])
  const left = bounds.left
  const right = bounds.left + bounds.width - 1

  for (let index = 1; index < route.points.length; index++) {
    const from = route.points[index - 1]!
    const to = route.points[index]!
    if (from.y !== to.y || !borderYs.has(from.y)) continue
    if (Math.min(Math.max(from.x, to.x), right) > Math.max(Math.min(from.x, to.x), left)) return true
  }
  return false
}

function routeRunsAlongVerticalBorder(
  route: { points: readonly { x: number; y: number }[] },
  bounds: { left: number; top: number; width: number; height: number },
): boolean {
  const borderXs = new Set([bounds.left, bounds.left + bounds.width - 1])
  const top = bounds.top
  const bottom = bounds.top + bounds.height - 1

  for (let index = 1; index < route.points.length; index++) {
    const from = route.points[index - 1]!
    const to = route.points[index]!
    if (from.x !== to.x || !borderXs.has(from.x)) continue
    if (Math.min(Math.max(from.y, to.y), bottom) > Math.max(Math.min(from.y, to.y), top)) return true
  }
  return false
}

function routeIntersectsBounds(
  route: { points: readonly { x: number; y: number }[] },
  bounds: { left: number; top: number; width: number; height: number },
): boolean {
  const right = bounds.left + bounds.width - 1
  const bottom = bounds.top + bounds.height - 1
  for (let index = 1; index < route.points.length; index++) {
    const from = route.points[index - 1]!
    const to = route.points[index]!
    if (from.x === to.x) {
      if (
        from.x >= bounds.left &&
        from.x <= right &&
        Math.max(from.y, to.y) >= bounds.top &&
        Math.min(from.y, to.y) <= bottom
      ) {
        return true
      }
    } else if (
      from.y >= bounds.top &&
      from.y <= bottom &&
      Math.max(from.x, to.x) >= bounds.left &&
      Math.min(from.x, to.x) <= right
    ) {
      return true
    }
  }
  return false
}

function terminalPointsTowardBounds(
  route: { points: readonly { x: number; y: number }[] },
  bounds: { left: number; top: number; width: number; height: number },
): boolean {
  const before = route.points.at(-2)!
  const end = route.points.at(-1)!
  const right = bounds.left + bounds.width - 1
  const bottom = bounds.top + bounds.height - 1
  if (end.x === bounds.left - 1 && end.y >= bounds.top && end.y <= bottom) return before.x < end.x && before.y === end.y
  if (end.x === right + 1 && end.y >= bounds.top && end.y <= bottom) return before.x > end.x && before.y === end.y
  if (end.y === bounds.top - 1 && end.x >= bounds.left && end.x <= right) return before.y < end.y && before.x === end.x
  if (end.y === bottom + 1 && end.x >= bounds.left && end.x <= right) return before.y > end.y && before.x === end.x
  return false
}

function boundsIntersect(
  left: { left: number; top: number; width: number; height: number },
  right: { left: number; top: number; width: number; height: number },
): boolean {
  return (
    left.left <= right.left + right.width - 1 &&
    left.left + left.width - 1 >= right.left &&
    left.top <= right.top + right.height - 1 &&
    left.top + left.height - 1 >= right.top
  )
}

function boundsContains(
  outer: { left: number; top: number; width: number; height: number },
  inner: { left: number; top: number; width: number; height: number },
): boolean {
  return (
    inner.left >= outer.left &&
    inner.top >= outer.top &&
    inner.left + inner.width <= outer.left + outer.width &&
    inner.top + inner.height <= outer.top + outer.height
  )
}

function routesIntersect(
  left: { points: readonly { x: number; y: number }[] },
  right: { points: readonly { x: number; y: number }[] },
): boolean {
  const occupied = new Set(orthogonalPathPoints(left.points).map((point) => `${point.x}:${point.y}`))
  return orthogonalPathPoints(right.points).some((point) => occupied.has(`${point.x}:${point.y}`))
}

function renderedDimensions(output: string): { width: number; height: number } {
  const lines = output.split("\n")
  return { width: Math.max(...lines.map((line) => stringWidth(line))), height: lines.length }
}

function expectResponsiveFlowchartValid(content: string, layoutMaxWidth: number) {
  const diagram = parseMermaidFlowchartDiagram(content)
  const options = { compact: true, layoutMaxWidth }
  const layout = layoutParsedFlowchartDiagram(diagram, options)
  const grid = drawParsedFlowchartDiagramGrid(diagram, options)
  const output = renderFlowchartDiagram(content, options)
  const nodes = [...layout.bounds.values()]

  expect(layout.diagram.direction).toBe("TD")
  for (let left = 0; left < nodes.lengt"#;

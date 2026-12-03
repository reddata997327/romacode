//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/test/layout-audit/harness.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { orthogonalPathPoints, segmentBetween, type DiagramPoint } from "../../core/geometry.js"
//   import { SpatialIndex, spatialPathClaim, spatialRectClaim } from "../../core/spatial.js"
//   import { diagramTextWidth } from "../../core/text.js"
//   import { splitDiagramLines } from "../../core/text-lines.js"
//   import { drawFlowchartDiagramGrid } from "../../flowchart/drawing.js"
//   import { layoutFlowchartDiagram } from "../../flowchart/layout.js"
//   import { flowchartRouteLabelLayout } from "../../flowchart/labels.js"
//   import { parseMermaidFlowchartDiagram } from "../../flowchart/parser.js"
//   import { createStateDiagramDrawing } from "../../state/drawing.js"
//   import type { StateDiagramBoxBounds } from "../../state/layout.js"
//   import { stateDiagramNoteConnector } from "../../state/note.js"
//   import { parseMermaidStateDiagram } from "../../state/parser.js"
//   import type { StateTransitionRenderPlan } from "../../state/routing.js"
//   import { isHiddenCompositeMarker } from "../../state/visible-model.js"
//   import { layoutFixtures, type LayoutFixture } from "./fixtures.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const auditViewports: Vec<f64> = vec![60, 80, 120];
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LayoutMetrics {
    pub width: f64,
    pub height: f64,
    pub area: f64,
    pub routeLength: f64,
    pub bends: f64,
    pub crossings: f64,
    pub sharedRouteCells: f64,
    pub overflow: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LayoutAudit {
    pub fixture: LayoutFixture,
    pub viewport: String /* (typeof auditViewports)[number] */,
    pub output: String,
    pub metrics: LayoutMetrics,
    pub violations: Vec<String>,
}
// Original TypeScript signature (returns LayoutAudit).
pub fn auditFixture(_fixture: LayoutFixture, _viewport: String /* (typeof auditViewports)[number] = 120 */) {
    // return fixture.kind === "flowchart" ? auditFlowchart(fixture, viewport) : auditState(fixture, viewport)
}
// Original TypeScript signature (returns LayoutAudit[]).
pub fn auditAllFixtures() {
    // return layoutFixtures().flatMap((fixture, index) => {
    //     if (fixture.curated) return auditViewports.map((viewport) => auditFixture(fixture, viewport))
    //     if (fixture.kind === "flowchart") {
    //       return auditFixture(fixture, auditViewports[index % auditViewports.length])
    //     }
    //     const viewport = fixture.profile === "short" ? 60 : fixture.profile === "unicode" ? 80 : 120
    //     return auditFixture(fixture, viewport)
    //   })
}
pub fn summarizeAudits(_audits: Vec<String /* readonly LayoutAudit */>) {
    // const summarize = (selected: readonly LayoutAudit[]) => ({
    //     runs: selected.length,
    //     sources: new Set(selected.map((audit) => audit.fixture.id)).size,
    //     violations: selected.reduce((total, audit) => total + audit.violations.length, 0),
    //     area: {
    //       p50: percentile(
    //         selected.map((audit) => audit.metrics.area),
    //         0.5,
    //       ),
    //       p95: percentile(
    //         selected.map((audit) => audit.metrics.area),
    //         0.95,
    //       ),
    //       max: Math.max(0, ...selected.map((audit) => audit.metrics.area)),
    //     },
    //     bends: {
    //       p95: percentile(
    //         selected.map((audit) => audit.metrics.bends),
    //         0.95,
    //       ),
    //       max: Math.max(0, ...selected.map((audit) => audit.metrics.bends)),
    //     },
    //     crossings: {
    //       total: selected.reduce((total, audit) => total + audit.metrics.crossings, 0),
    //       max: Math.max(0, ...selected.map((audit) => audit.metrics.crossings)),
    //     },
    //     routeLength: {
    //       p95: percentile(
    //         selected.map((audit) => audit.metrics.routeLength),
    //         0.95,
    //       ),
    //       max: Math.max(0, ...selected.map((audit) => audit.metrics.routeLength)),
    //     },
    //     sharedRouteCells: {
    //       p95: percentile(
    //         selected.map((audit) => audit.metrics.sharedRouteCells),
    //         0.95,
    //       ),
    //       max: Math.max(0, ...selected.map((audit) => audit.metrics.sharedRouteCells)),
    //     },
    //     overflow: {
    //       p95: percentile(
    //         selected.map((audit) => audit.metrics.overflow),
    //         0.95,
    //       ),
    //       max: Math.max(0, ...selected.map((audit) => audit.metrics.overflow)),
    //     },
    //   })
    //   return {
    //     total: summarize(audits),
    //     flowchart: summarize(audits.filter((audit) => audit.fixture.kind === "flowchart")),
    //     state: summarize(audits.filter((audit) => audit.fixture.kind === "state")),
    //   }
}
// Original TypeScript signature (returns LayoutAudit[]).
pub fn worstAudits(_audits: Vec<String /* readonly LayoutAudit */>, _metric: String /* keyof LayoutMetrics */, _limit___10: String) {
    // return [...audits]
    //     .sort(
    //       (left, right) => right.metrics[metric] - left.metrics[metric] || left.fixture.id.localeCompare(right.fixture.id),
    //     )
    //     .slice(0, limit)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Bounds = Pick<StateDiagramBoxBounds, "left" | "top" | "width" | "height">
type AuditedRoute = {
  from: string
  to: string
  points: readonly DiagramPoint[]
}

function finiteBounds(bounds: Bounds): boolean {
  return (
    [bounds.left, bounds.top, bounds.width, bounds.height].every(Number.isFinite) &&
    bounds.width > 0 &&
    bounds.height > 0
  )
}

function boundsOverlap(left: Bounds, right: Bounds): boolean {
  return (
    left.left < right.left + right.width &&
    left.left + left.width > right.left &&
    left.top < right.top + right.height &&
    left.top + left.height > right.top
  )
}

function boundsContain(outer: Bounds, inner: Bounds): boolean {
  return (
    inner.left >= outer.left &&
    inner.top >= outer.top &&
    inner.left + inner.width <= outer.left + outer.width &&
    inner.top + inner.height <= outer.top + outer.height
  )
}

function pointInBounds(point: DiagramPoint, bounds: Bounds): boolean {
  return (
    point.x >= bounds.left &&
    point.x < bounds.left + bounds.width &&
    point.y >= bounds.top &&
    point.y < bounds.top + bounds.height
  )
}

function pointTouchesBounds(point: DiagramPoint, bounds: Bounds): boolean {
  if (pointInBounds(point, bounds)) return true
  return (
    ((point.x === bounds.left - 1 || point.x === bounds.left + bounds.width) &&
      point.y >= bounds.top &&
      point.y < bounds.top + bounds.height) ||
    ((point.y === bounds.top - 1 || point.y === bounds.top + bounds.height) &&
      point.x >= bounds.left &&
      point.x < bounds.left + bounds.width)
  )
}

function isOrthogonal(points: readonly DiagramPoint[]): boolean {
  return points.every((point, index) => {
    if (
      !Number.isFinite(point.x) ||
      !Number.isFinite(point.y) ||
      !Number.isInteger(point.x) ||
      !Number.isInteger(point.y)
    )
      return false
    const previous = points[index - 1]
    return !previous || previous.x === point.x || previous.y === point.y
  })
}

function expandedPath(points: readonly DiagramPoint[]): DiagramPoint[] {
  if (!isOrthogonal(points)) return []
  return orthogonalPathPoints(points)
}

function routeLength(points: readonly DiagramPoint[]): number {
  return routeSegments(points).reduce((total, segment) => total + segment.length, 0)
}

function routeBends(points: readonly DiagramPoint[]): number {
  const directions = points.slice(1).flatMap((point, index) => {
    const previous = points[index]
    if (point.x === previous.x && point.y !== previous.y) return ["y"]
    if (point.y === previous.y && point.x !== previous.x) return ["x"]
    return []
  })
  return directions.slice(1).filter((axis, index) => axis !== directions[index]).length
}

function routeSegments(points: readonly DiagramPoint[]) {
  return points.slice(1).flatMap((point, index) => segmentBetween(points[index]!, point) ?? [])
}

function crossingCount(routes: readonly AuditedRoute[]): number {
  let count = 0
  for (const [index, route] of routes.entries()) {
    for (const other of routes.slice(index + 1)) {
      for (const segment of routeSegments(route.points)) {
        for (const otherSegment of routeSegments(other.points)) {
          if (segment.axis === otherSegment.axis) continue
          const horizontal = segment.axis === "x" ? segment : otherSegment
          const vertical = segment.axis === "y" ? segment : otherSegment
          const x = vertical.from.x
          const y = horizontal.from.y
          const horizontalMin = Math.min(horizontal.from.x, horizontal.to.x)
          const horizontalMax = Math.max(horizontal.from.x, horizontal.to.x)
          const verticalMin = Math.min(vertical.from.y, vertical.to.y)
          const verticalMax = Math.max(vertical.from.y, vertical.to.y)
          if (x <= horizontalMin || x >= horizontalMax || y <= verticalMin || y >= verticalMax) continue
          count++
        }
      }
    }
  }
  return count
}

function sharedRouteCellCount(routes: readonly AuditedRoute[]): number {
  let count = 0
  const cells = routes.map((route) => new Set(expandedPath(route.points).map((point) => `${point.x}:${point.y}`)))
  for (const [index, routeCells] of cells.entries()) {
    for (const other of cells.slice(index + 1)) {
      for (const cell of routeCells) if (other.has(cell)) count++
    }
  }
  return count
}

function metrics(
  width: number,
  height: number,
  routes: readonly AuditedRoute[],
  viewport: (typeof auditViewports)[number],
): LayoutMetrics {
  return {
    width,
    height,
    area: width * height,
    routeLength: routes.reduce((total, route) => total + routeLength(route.points), 0),
    bends: routes.reduce((total, route) => total + routeBends(route.points), 0),
    crossings: crossingCount(routes),
    sharedRouteCells: sharedRouteCellCount(routes),
    overflow: Math.max(0, width - viewport),
  }
}

function requireOutputLines(output: string, lines: readonly string[], owner: string, violations: string[]): void {
  for (const line of lines.map((line) => line.trim()).filter(Boolean)) {
    if (!output.includes(line)) violations.push(`${owner} content missing: ${JSON.stringify(line)}`)
  }
}

function validateRoutes(
  routes: readonly AuditedRoute[],
  bounds: ReadonlyMap<string, Bounds>,
  bodyIds: readonly string[],
  violations: string[],
): void {
  for (const [index, route] of routes.entries()) {
    if (route.points.length < 2) {
      violations.push(`route ${index} ${route.from}->${route.to} is empty`)
      continue
    }
    if (!isOrthogonal(route.points))
      violations.push(`route ${index} ${route.from}->${route.to} is not finite and orthogonal`)
    const from = bounds.get(route.from)
    const to = bounds.get(route.to)
    if (!from || !to) {
      violations.push(`route ${index} ${route.from}->${route.to} has a missing endpoint bound`)
      continue
    }
    if (!pointTouchesBounds(route.points[0], from))
      violations.push(`route ${index} does not touch source ${route.from}`)
    if (!pointTouchesBounds(route.points.at(-1)!, to))
   "#;

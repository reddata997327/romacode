//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/flowchart/routing.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { diagramTextWidth, splitDiagramLines } from "../core/text.js"
//   import { flowchartEdgeLabelLayout, flowchartRouteLabelLayout, type FlowchartEdgeLabelLayout } from "./labels.js"
//   import type {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns FlowchartEdgeRoute[]).
pub fn routeFlowchartEdges(_diagram: FlowchartDiagram, _bounds: String /* Map<string */, _FlowchartNodeBounds_: String, _directionForEdge: String /* (edge: FlowchartEdge) => FlowchartDirection = () => diagram.direction */, _subgraphBounds: String /* ReadonlyMap<string */, _FlowchartSubgraphBounds_: String, _targetWidth: f64, _directionAligned___false: String, _lockedRoutes: String /* ReadonlyMap<FlowchartEdge */, _FlowchartEdgeRoute_: String) {
    // const routedDiagram = { ...diagram, edges: diagram.edges.filter((edge) => !edge.orderOnly) }
    //   const endpoints = new Map<string, FlowchartEndpointBounds>([
    //     ...(subgraphBounds ? [...subgraphBounds] : []),
    //     ...bounds,
    //   ])
    //   const handled = new Set<FlowchartEdge>()
    //   const routes: FlowchartEdgeRoute[] = []
    //   if (lockedRoutes) {
    //     for (const [edge, route] of lockedRoutes) {
    //       routes.push(route)
    //       handled.add(edge)
    //     }
    //   }
    //   const leftBoundary = subgraphBounds
    //     ? Math.min(...[...bounds.values(), ...subgraphBounds.values()].map((bound) => bound.left))
    //     : undefined
    //
    //   routeParallelEdges(routedDiagram, endpoints, directionForEdge, directionAligned, handled, routes)
    //
    //   for (const direction of ["LR", "RL"] satisfies FlowchartDirection[]) {
    //     const horizontalEdges = routedDiagram.edges.filter(
    //       (edge) => !handled.has(edge) && directionForEdge(edge) === direction,
    //     )
    //     if (horizontalEdges.length === 0) continue
    //     const records = horizontalForwardRecords(horizontalEdges, endpoints, direction)
    //     routeHorizontalFanOut(records, endpoints, direction, handled, routes)
    //     routeHorizontalFanIn(records, direction, handled, routes)
    //   }
    //
    //   routeHorizontalSubgraphExitFanIn(routedDiagram, endpoints, subgraphBounds, handled, routes)
    //   routeHorizontalSubgraphEntries(routedDiagram, endpoints, subgraphBounds, handled, routes)
    //
    //   for (const direction of ["TD", "TB", "BT"] satisfies FlowchartDirection[]) {
    //     const verticalEdges = routedDiagram.edges.filter(
    //       (edge) => !handled.has(edge) && directionForEdge(edge) === direction,
    //     )
    //     if (verticalEdges.length === 0) continue
    //     const records = verticalForwardRecords(verticalEdges, endpoints, direction)
    //     routeVerticalFanOut(records, direction, handled, routes)
    //     routeVerticalFanIn(records, direction, handled, routes)
    //   }
    //
    //   for (const edge of routedDiagram.edges) {
    //     if (handled.has(edge)) continue
    //     const from = endpoints.get(edge.from)
    //     const to = endpoints.get(edge.to)
    //     if (!from || !to) continue
    //     routes.push({ edge, points: edgePath(from, to, directionForEdge(edge), leftBoundary) })
    //   }
    //   for (let index = routes.length - 1; index >= 0; index--) {
    //     if (lockedRoutes?.has(routes[index]!.edge)) continue
    //     routes[index] = avoidNodeObstacles(routes[index]!, routes, bounds, endpoints, subgraphBounds, index, routedDiagram)
    //   }
    //   const subgraphs = diagram.subgraphs ?? []
    //   const subgraphById = new Map(subgraphs.map((subgraph) => [subgraph.id, subgraph]))
    //   const containers = (id: string) => {
    //     const ids = new Set<string>()
    //     const directSubgraph = subgraphById.get(id)
    //     let current = directSubgraph
    //       ? directSubgraph.parentId
    // // ... (truncated 40 lines)
}
pub fn avoidFlowchartFrameBorders(_routes: Vec<String /* readonly FlowchartEdgeRoute */>, _bounds: String /* ReadonlyMap<string */, _FlowchartNodeBounds_: String, _subgraphBounds: String /* ReadonlyMap<string */, _FlowchartSubgraphBounds_: String) {
    // const endpoints = new Map<string, FlowchartEndpointBounds>([...subgraphBounds, ...bounds])
    //   const inside = (node: FlowchartEndpointBounds, frame: FlowchartSubgraphBounds) =>
    //     node.id !== frame.id &&
    //     node.left >= frame.left &&
    //     node.top >= frame.top &&
    //     node.left + node.width <= frame.left + frame.width &&
    //     node.top + node.height <= frame.top + frame.height
    //
    //   for (const route of routes) {
    //     const source = endpoints.get(route.edge.from)
    //     const target = endpoints.get(route.edge.to)
    //     for (const frame of subgraphBounds.values()) {
    //       const inward = Boolean(source && target && inside(source, frame) && inside(target, frame))
    //       const right = frame.left + frame.width - 1
    //       const bottom = frame.top + frame.height - 1
    //       const points: FlowchartPoint[] = [route.points[0]!]
    //       for (let index = 1; index < route.points.length; index++) {
    //         const from = route.points[index - 1]!
    //         const to = route.points[index]!
    //         const segment = segmentBetween(from, to)
    //         if (!segment) continue
    //         const span = segmentSpan(segment)
    //         const horizontalSide =
    //           segment.axis === "x" && Math.min(span.end, right) > Math.max(span.start, frame.left)
    //             ? segment.from.y === frame.top
    //               ? "top"
    //               : segment.from.y === bottom
    //                 ? "bottom"
    //                 : undefined
    //             : undefined
    //         const verticalSide =
    //           segment.axis === "y" && Math.min(span.end, bottom) > Math.max(span.start, frame.top)
    //             ? segment.from.x === frame.left
    //               ? "left"
    //               : segment.from.x === right
    //                 ? "right"
    //                 : undefined
    //             : undefined
    //         if (!horizontalSide && !verticalSide) {
    //           points.push(to)
    //           continue
    //         }
    //
    //         const offset = horizontalSide
    //           ? horizontalSide === "top"
    //             ? frame.top + (inward ? 1 : -1)
    //             : bottom + (inward ? -1 : 1)
    //           : verticalSide === "left"
    //             ? frame.left + (inward ? 1 : -1)
    //             : right + (inward ? -1 : 1)
    //         if (horizontalSide) points.push({ x: from.x, y: offset }, { x: to.x, y: offset }, to)
    //         else points.push({ x: offset, y: from.y }, { x: offset, y: to.y }, to)
    //       }
    //       route.points = pathThrough(points)
    //     }
    //   }
}
// Original TypeScript signature (returns ).
pub fn flowchartSourceConnector(_from: FlowchartEndpointBounds, _sourcePoint: FlowchartPoint) {
    // x: number; y: number; char: string
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const BUS_CLEARANCE = 3
const NODE_CLEARANCE = 2
const ROUTING_CANDIDATE_BUDGET = 1024
type HorizontalTravel = Extract<DiagramDirection, "left" | "right">
type VerticalTravel = Extract<DiagramDirection, "up" | "down">
type PortRole = "source" | "target"

interface EdgeRecord {
  edge: FlowchartEdge
  sourcePort: FlowchartPoint
  targetPort: FlowchartPoint
}

function isVerticalDirection(direction: FlowchartDirection): boolean {
  return direction === "TB" || direction === "TD" || direction === "BT"
}

function verticalTravel(from: FlowchartEndpointBounds, to: FlowchartEndpointBounds): VerticalTravel {
  return centerCoordinate(to, "y") >= centerCoordinate(from, "y") ? "down" : "up"
}

function isVerticalBackEdge(
  from: FlowchartEndpointBounds,
  to: FlowchartEndpointBounds,
  direction: FlowchartDirection,
): boolean {
  return direction === "BT"
    ? centerCoordinate(to, "y") > centerCoordinate(from, "y")
    : centerCoordinate(to, "y") < centerCoordinate(from, "y")
}

function isHorizontalBackEdge(
  from: FlowchartEndpointBounds,
  to: FlowchartEndpointBounds,
  direction: FlowchartDirection,
): boolean {
  return direction === "RL"
    ? centerCoordinate(to, "x") > centerCoordinate(from, "x")
    : centerCoordinate(to, "x") < centerCoordinate(from, "x")
}

function horizontalTravel(
  from: FlowchartEndpointBounds,
  to: FlowchartEndpointBounds,
  direction: FlowchartDirection,
): HorizontalTravel {
  const targetIsRight = centerCoordinate(to, "x") > centerCoordinate(from, "x")
  const targetIsSameOrRight = centerCoordinate(to, "x") >= centerCoordinate(from, "x")
  return direction === "RL" ? (targetIsRight ? "right" : "left") : targetIsSameOrRight ? "right" : "left"
}

function isSubgraphBounds(bounds: FlowchartEndpointBounds): bounds is FlowchartSubgraphBounds {
  return "labelSide" in bounds
}

function clearSubgraphTitlePort(bounds: FlowchartEndpointBounds, port: FlowchartPoint, role: PortRole): FlowchartPoint {
  if (role !== "source" || !isSubgraphBounds(bounds) || bounds.label.length === 0) return port
  const connector = flowchartSourceConnector(bounds, port)
  const title = subgraphTitleBounds(bounds)
  const overlapsTitle =
    connector.y >= title.top &&
    connector.y < title.top + title.height &&
    connector.x >= title.left &&
    connector.x < title.left + title.width
  if (!overlapsTitle) return port
  const afterTitleX = title.left + title.width
  if (afterTitleX <= bounds.left + bounds.width - 2) return { x: afterTitleX, y: port.y }
  if (title.left - 1 >= bounds.left + 1) return { x: title.left - 1, y: port.y }
  return port
}

function endpointSidePoint(bounds: FlowchartEndpointBounds, side: DiagramSide, role: PortRole): FlowchartPoint {
  return clearSubgraphTitlePort(bounds, boundsSidePoint(bounds, side), role)
}

function verticalBackEdgePath(
  from: FlowchartEndpointBounds,
  to: FlowchartEndpointBounds,
  leftBoundary?: number,
): FlowchartPoint[] {
  const start = endpointSidePoint(from, "left", "source")
  const end = endpointSidePoint(to, "left", "target")
  const busX = Math.min(
    afterFarthestCoordinate([start, end], "x", "left", BUS_CLEARANCE),
    leftBoundary === undefined ? Number.POSITIVE_INFINITY : leftBoundary - BUS_CLEARANCE * 2,
  )
  return pathViaLane(start, lane("x", busX), end)
}

function verticalForwardEdgePath(from: FlowchartEndpointBounds, to: FlowchartEndpointBounds): FlowchartPoint[] {
  const travel = verticalTravel(from, to)
  const startSide = sideForDirection(travel)
  const endSide = oppositeSide(startSide)
  const sourceCenter = boundsCenter(from)
  const targetCenter = boundsCenter(to)
  const snapped = withCoordinate(
    boundsSidePoint(from, startSide),
    "x",
    snapCoordinate(sourceCenter.x, targetCenter.x, 1),
  )
  const start = clearSubgraphTitlePort(from, snapped, "source")
  const end = endpointSidePoint(to, endSide, "target")
  return orthogonalPath(start, end, { preferredAxis: "y" })
}

function horizontalBackEdgePath(from: FlowchartEndpointBounds, to: FlowchartEndpointBounds): FlowchartPoint[] {
  const start = endpointSidePoint(from, "top", "source")
  const end = endpointSidePoint(to, "top", "target")
  const busY = afterFarthestCoordinate([start, end], "y", "up", BUS_CLEARANCE)
  return pathViaLane(start, lane("y", busY), end)
}

function horizontalEdgePath(
  from: FlowchartEndpointBounds,
  to: FlowchartEndpointBounds,
  direction: FlowchartDirection,
): FlowchartPoint[] {
  const overlapsHorizontally = from.left < to.left + to.width && to.left < from.left + from.width
  if (overlapsHorizontally) return verticalForwardEdgePath(from, to)

  if (isHorizontalBackEdge(from, to, direction)) return horizontalBackEdgePath(from, to)

  const travel = horizontalTravel(from, to, direction)
  const startSide = sideForDirection(travel)
  return orthogonalPath(
    endpointSidePoint(from, startSide, "source"),
    endpointSidePoint(to, oppositeSide(startSide), "target"),
    {
      preferredAxis: "x",
    },
  )
}

function selfEdgePath(bounds: FlowchartEndpointBounds, laneOffset = 0): FlowchartPoint[] {
  const start = endpointSidePoint(bounds, "right", "source")
  const end = endpointSidePoint(bounds, "bottom", "target")
  const rightLaneX = bounds.left + bounds.width + BUS_CLEARANCE + laneOffset
  const bottomLaneY = bounds.top + bounds.height + 1 + laneOffset
  return [start, { x: rightLaneX, y: start.y }, { x: rightLaneX, y: bottomLaneY }, { x: end.x, y: bottomLaneY }, end]
}

function parallelEdgePath(
  from: FlowchartEndpointBounds,
  to: FlowchartEndpointBounds,
  axis: DiagramAxis,
  laneCoordinate: number,
): FlowchartPoint[] {
  if (axis === "y") {
    const start = endpointSidePoint(from, "bottom", "source")
    const end = endpointSidePoint(to, "bottom", "target")
    return pathViaLane(start, lane("y", laneCoordinate), end)
  }

  const start = endpointSidePoint(from, "right", "source")
  const end = endpointSidePoint(to, "right", "target")
  return pathViaLane(start, lane("x", laneCoordinate), e"#;

//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/core/geometry.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum DiagramAxis {
    X,
    Y,
}
impl DiagramAxis {
    pub fn as_str(&self) -> &'static str {
        match self {
            DiagramAxis::X => "x",
            DiagramAxis::Y => "y",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum DiagramDirection {
    Up,
    Down,
    Left,
    Right,
}
impl DiagramDirection {
    pub fn as_str(&self) -> &'static str {
        match self {
            DiagramDirection::Up => "up",
            DiagramDirection::Down => "down",
            DiagramDirection::Left => "left",
            DiagramDirection::Right => "right",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum DiagramSide {
    Left,
    Right,
    Top,
    Bottom,
}
impl DiagramSide {
    pub fn as_str(&self) -> &'static str {
        match self {
            DiagramSide::Left => "left",
            DiagramSide::Right => "right",
            DiagramSide::Top => "top",
            DiagramSide::Bottom => "bottom",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiagramPoint {
    pub x: f64,
    pub y: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiagramBounds {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
    pub centerX: f64,
    pub centerY: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiagramSegment {
    pub from: DiagramPoint,
    pub to: DiagramPoint,
    pub axis: DiagramAxis,
    pub direction: DiagramDirection,
    pub length: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiagramLane {
    pub axis: DiagramAxis,
    pub coordinate: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiagramSpan {
    pub start: f64,
    pub end: f64,
}
// Original TypeScript signature (returns DiagramPoint).
pub fn point(_x: f64, _y: f64) {
    // return { x, y }
}
// Original TypeScript signature (returns DiagramBounds).
pub fn diagramBoundsFromRect(_left: f64, _top: f64, _width: f64, _height: f64) {
    // return {
    //     left,
    //     top,
    //     width,
    //     height,
    //     centerX: left + Math.floor(width / 2),
    //     centerY: top + Math.floor(height / 2),
    //   }
}
pub fn translateDiagramBounds(_bounds: DiagramBounds, _dx: f64, _dy: f64) {
    // bounds.left += dx
    //   bounds.top += dy
    //   bounds.centerX += dx
    //   bounds.centerY += dy
}
// Original TypeScript signature (returns DiagramBounds | undefined).
pub fn diagramBoundsFromBounds(_bounds: Vec<String /* readonly DiagramBounds */>) {
    // if (bounds.length === 0) return undefined
    //   const left = Math.min(...bounds.map((bound) => bound.left))
    //   const top = Math.min(...bounds.map((bound) => bound.top))
    //   const right = Math.max(...bounds.map((bound) => bound.left + bound.width))
    //   const bottom = Math.max(...bounds.map((bound) => bound.top + bound.height))
    //   return diagramBoundsFromRect(left, top, right - left, bottom - top)
}
// Original TypeScript signature (returns DiagramBounds | undefined).
pub fn diagramBoundsFromPoints(_points: Vec<String /* readonly DiagramPoint */>) {
    // if (points.length === 0) return undefined
    //   const left = Math.min(...points.map((point) => point.x))
    //   const top = Math.min(...points.map((point) => point.y))
    //   const right = Math.max(...points.map((point) => point.x))
    //   const bottom = Math.max(...points.map((point) => point.y))
    //   return diagramBoundsFromRect(left, top, right - left + 1, bottom - top + 1)
}
// Original TypeScript signature (returns number).
pub fn coordinate(_point: DiagramPoint, _axis: DiagramAxis) {
    // return point[axis]
}
// Original TypeScript signature (returns DiagramPoint).
pub fn withCoordinate(_point: DiagramPoint, _axis: DiagramAxis, _value: f64) {
    // return axis === "x" ? { x: value, y: point.y } : { x: point.x, y: value }
}
// Original TypeScript signature (returns DiagramPoint).
pub fn shiftPoint(_point: DiagramPoint, _direction: DiagramDirection, _distance___1: String) {
    // switch (direction) {
    //     case "left":
    //       return { x: point.x - distance, y: point.y }
    //     case "right":
    //       return { x: point.x + distance, y: point.y }
    //     case "up":
    //       return { x: point.x, y: point.y - distance }
    //     case "down":
    //       return { x: point.x, y: point.y + distance }
    //   }
}
// Original TypeScript signature (returns DiagramPoint).
pub fn clampPoint(_point: DiagramPoint, _min: String /* DiagramPoint = { x: 0, y: 0 } */) {
    // return { x: Math.max(min.x, point.x), y: Math.max(min.y, point.y) }
}
// Original TypeScript signature (returns boolean).
pub fn samePoint(_left: DiagramPoint, _right: DiagramPoint) {
    // return left.x === right.x && left.y === right.y
}
// Original TypeScript signature (returns DiagramAxis).
pub fn directionAxis(_direction: DiagramDirection) {
    // return DIRECTION_AXIS[direction]
}
// Original TypeScript signature (returns -1 | 1).
pub fn directionSign(_direction: DiagramDirection) {
    // return DIRECTION_SIGN[direction]
}
// Original TypeScript signature (returns DiagramSide).
pub fn sideForDirection(_direction: DiagramDirection) {
    // return DIRECTION_SIDE[direction]
}
// Original TypeScript signature (returns DiagramSide).
pub fn oppositeSide(_side: DiagramSide) {
    // return OPPOSITE_SIDE[side]
}
// Original TypeScript signature (returns DiagramDirection | undefined).
pub fn directionBetween(_from: DiagramPoint, _to: DiagramPoint) {
    // if (from.y === to.y) {
    //     if (to.x > from.x) return "right"
    //     if (to.x < from.x) return "left"
    //   }
    //   if (from.x === to.x) {
    //     if (to.y > from.y) return "down"
    //     if (to.y < from.y) return "up"
    //   }
    //   return undefined
}
// Original TypeScript signature (returns DiagramPoint).
pub fn boundsCenter(_bounds: DiagramBounds) {
    // return point(bounds.centerX, bounds.centerY)
}
// Original TypeScript signature (returns DiagramPoint).
pub fn boundsSidePoint(_bounds: DiagramBounds, _side: DiagramSide, _surface: String /* "border" | "outside" = "outside" */) {
    // switch (side) {
    //     case "left":
    //       return point(bounds.left - (surface === "outside" ? 1 : 0), bounds.centerY)
    //     case "right":
    //       return point(bounds.left + bounds.width - (surface === "outside" ? 0 : 1), bounds.centerY)
    //     case "top":
    //       return point(bounds.centerX, bounds.top - (surface === "outside" ? 1 : 0))
    //     case "bottom":
    //       return point(bounds.centerX, bounds.top + bounds.height - (surface === "outside" ? 0 : 1))
    //   }
}
// Original TypeScript signature (returns number).
pub fn centerCoordinate(_bounds: DiagramBounds, _axis: DiagramAxis) {
    // return axis === "x" ? bounds.centerX : bounds.centerY
}
// Original TypeScript signature (returns number).
pub fn snapCoordinate(_source: f64, _target: f64, _tolerance: f64) {
    // return Math.abs(source - target) <= tolerance ? target : source
}
// Original TypeScript signature (returns DiagramPoint[]).
pub fn pathThrough(_points: Vec<String /* readonly DiagramPoint */>) {
    // const path: DiagramPoint[] = []
    //   for (const next of points) {
    //     if (!path.length || !samePoint(path[path.length - 1]!, next)) path.push(point(next.x, next.y))
    //   }
    //   return path
}
// Original TypeScript signature (returns DiagramLane).
pub fn lane(_axis: DiagramAxis, _coordinate: f64) {
    // return { axis, coordinate }
}
// Original TypeScript signature (returns DiagramPoint[]).
pub fn pathViaLane(_start: DiagramPoint, _routeLane: DiagramLane, _end: DiagramPoint) {
    // return pathThrough([
    //     start,
    //     withCoordinate(start, routeLane.axis, routeLane.coordinate),
    //     withCoordinate(end, routeLane.axis, routeLane.coordinate),
    //     end,
    //   ])
}
// Original TypeScript signature (returns DiagramPoint[]).
pub fn orthogonalPath(_start: DiagramPoint, _end: DiagramPoint, _options: String /* { preferredAxis?: DiagramAxis; terminalClearance?: number } = {} */) {
    // if (start.x === end.x || start.y === end.y) return pathThrough([start, end])
    //
    //   const laneAxis = options.preferredAxis ?? dominantAxis(start, end)
    //   return pathViaLane(start, lane(laneAxis, terminalLane(start, end, laneAxis, options.terminalClearance ?? 4)), end)
}
// Original TypeScript signature (returns DiagramSegment | undefined).
pub fn segmentBetween(_from: DiagramPoint, _to: DiagramPoint) {
    // const direction = directionBetween(from, to)
    //   if (!direction) return undefined
    //   return {
    //     from,
    //     to,
    //     axis: directionAxis(direction),
    //     direction,
    //     length: Math.abs(coordinate(to, directionAxis(direction)) - coordinate(from, directionAxis(direction))),
    //   }
}
pub fn walkOrthogonalSegment(_from: DiagramPoint, _to: DiagramPoint, _includeStart: bool, _visit: String /* (point: DiagramPoint) => boolean | void */) {
    // const direction = directionBetween(from, to)
    //   if (!direction) return
    //
    //   const dx = direction === "right" ? 1 : direction === "left" ? -1 : 0
    //   const dy = direction === "down" ? 1 : direction === "up" ? -1 : 0
    //   let cursor = includeStart ? from : point(from.x + dx, from.y + dy)
    //
    //   while (!samePoint(cursor, to)) {
    //     if (visit(cursor) === false) return
    //     cursor = point(cursor.x + dx, cursor.y + dy)
    //   }
}
// Original TypeScript signature (returns DiagramPoint[]).
pub fn orthogonalPathPoints(_points: Vec<String /* readonly DiagramPoint */>) {
    // const path: DiagramPoint[] = []
    //   for (let index = 1; index < points.length; index++) {
    //     const from = points[index - 1]!
    //     const to = points[index]!
    //     const direction = directionBetween(from, to)
    //     if (!direction) continue
    //
    //     const dx = direction === "right" ? 1 : direction === "left" ? -1 : 0
    //     const dy = direction === "down" ? 1 : direction === "up" ? -1 : 0
    //     let cursor = path.length === 0 ? point(from.x, from.y) : point(from.x + dx, from.y + dy)
    //     while (true) {
    //       path.push(cursor)
    //       if (samePoint(cursor, to)) break
    //       cursor = point(cursor.x + dx, cursor.y + dy)
    //     }
    //   }
    //   return path
}
// Original TypeScript signature (returns DiagramSpan).
pub fn orderedSpan(_left: f64, _right: f64) {
    // return left <= right ? { start: left, end: right } : { start: right, end: left }
}
// Original TypeScript signature (returns DiagramSpan).
pub fn segmentSpan(_segment: DiagramSegment) {
    // return orderedSpan(coordinate(segment.from, segment.axis), coordinate(segment.to, segment.axis))
}
// Original TypeScript signature (returns DiagramPoint).
pub fn pointOnSegment(_segment: DiagramSegment, _coordinateValue: f64) {
    // return withCoordinate(segment.from, segment.axis, coordinateValue)
}
// Original TypeScript signature (returns DiagramSpan).
pub fn insetSpan(_span: DiagramSpan, _amount: f64) {
    // return { start: span.start + amount, end: span.end - amount }
}
// Original TypeScript signature (returns number).
pub fn spanCapacity(_span: DiagramSpan) {
    // return Math.max(0, span.end - span.start + 1)
}
// Original TypeScript signature (returns number).
pub fn centeredSpanStart(_span: DiagramSpan, _width: f64) {
    // return span.start + Math.floor((spanCapacity(span) - width) / 2)
}
// Original TypeScript signature (returns number).
pub fn midpoint(_span: DiagramSpan) {
    // return Math.round((span.start + span.end) / 2)
}
// Original TypeScript signature (returns number).
pub fn advanceCoordinate(_origin: f64, _direction: DiagramDirection, _distance: f64) {
    // return origin + directionSign(direction) * distance
}
// Original TypeScript signature (returns number).
pub fn beforeNearestCoordinate(_points: Vec<String /* readonly DiagramPoint */>, _axis: DiagramAxis, _direction: DiagramDirection, _clearance: f64) {
    // const coordinates = points.map((point) => coordinate(point, axis))
    //   const nearest = directionSign(direction) > 0 ? Math.min(...coordinates) : Math.max(...coordinates)
    //   return advanceCoordinate(nearest, direction, -clearance)
}
// Original TypeScript signature (returns number).
pub fn afterFarthestCoordinate(_points: Vec<String /* readonly DiagramPoint */>, _axis: DiagramAxis, _direction: DiagramDirection, _clearance: f64) {
    // const coordinates = points.map((point) => coordinate(point, axis))
    //   const farthest = directionSign(direction) > 0 ? Math.max(...coordinates) : Math.min(...coordinates)
    //   return advanceCoordinate(farthest, direction, clearance)
}
// Original TypeScript signature (returns number).
pub fn keepBefore(_preferred: f64, _boundary: f64, _direction: DiagramDirection) {
    // return directionSign(direction) > 0 ? Math.min(preferred, boundary) : Math.max(preferred, boundary)
}
// Original TypeScript signature (returns number).
pub fn keepAfter(_preferred: f64, _boundary: f64, _direction: DiagramDirection) {
    // return directionSign(direction) > 0 ? Math.max(preferred, boundary) : Math.min(preferred, boundary)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const DIRECTION_AXIS = {
  left: "x",
  right: "x",
  up: "y",
  down: "y",
} as const satisfies Record<DiagramDirection, DiagramAxis>

const DIRECTION_SIGN = {
  left: -1,
  right: 1,
  up: -1,
  down: 1,
} as const satisfies Record<DiagramDirection, -1 | 1>

const DIRECTION_SIDE = {
  left: "left",
  right: "right",
  up: "top",
  down: "bottom",
} as const satisfies Record<DiagramDirection, DiagramSide>

const OPPOSITE_SIDE = {
  left: "right",
  right: "left",
  top: "bottom",
  bottom: "top",
} as const satisfies Record<DiagramSide, DiagramSide>













































function dominantAxis(start: DiagramPoint, end: DiagramPoint): DiagramAxis {
  return Math.abs(end.x - start.x) >= Math.abs(end.y - start.y) ? "x" : "y"
}

function terminalLane(start: DiagramPoint, end: DiagramPoint, axis: DiagramAxis, terminalClearance: number): number {
  const startCoordinate = coordinate(start, axis)
  const endCoordinate = coordinate(end, axis)
  const delta = endCoordinate - startCoordinate
  const sign = Math.sign(delta)
  if (sign === 0) return endCoordinate
  return endCoordinate - sign * Math.min(terminalClearance, Math.max(1, Math.abs(delta) - 1))
}"#;

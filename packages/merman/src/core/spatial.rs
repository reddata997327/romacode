//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/core/spatial.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { orthogonalPathPoints, type DiagramBounds, type DiagramPoint } from "./geometry.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum SpatialRole {
    Body,
    Boundary,
    Terminal,
    Route,
    Label,
}
impl SpatialRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            SpatialRole::Body => "body",
            SpatialRole::Boundary => "boundary",
            SpatialRole::Terminal => "terminal",
            SpatialRole::Route => "route",
            SpatialRole::Label => "label",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpatialSpan {
    pub y: f64,
    pub fromX: f64,
    pub toX: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpatialClaim {
    pub id: String,
    pub owner: String,
    pub role: SpatialRole,
    pub spans: Vec<String /* readonly SpatialSpan */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpatialContact {
    pub owner: String,
    pub points: Vec<String /* readonly DiagramPoint */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpatialConflict {
    pub moving: SpatialClaim,
    pub existing: SpatialClaim,
    pub point: DiagramPoint,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpatialClearance {
    pub x: f64,
    pub y: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpatialCollisionPolicy {
    pub contacts: Option<Vec<String /* readonly SpatialContact */>>,
    pub clearance: Option<String /* number | SpatialClearance | Partial<Record<SpatialRole, number | SpatialClearance>> */>,
}
// Original TypeScript signature (returns SpatialSpan[]).
pub fn spatialRectSpans(_bounds: String /* Pick<DiagramBounds */, __left_____top_____width_____height__: String) {
    // assertFiniteInteger(bounds.left, "bounds.left")
    //   assertFiniteInteger(bounds.top, "bounds.top")
    //   assertFiniteInteger(bounds.width, "bounds.width")
    //   assertFiniteInteger(bounds.height, "bounds.height")
    //   if (bounds.width <= 0 || bounds.height <= 0) throw new RangeError("Spatial bounds must have positive dimensions")
    //   return Array.from({ length: bounds.height }, (_, offset) =>
    //     normalizedSpan(bounds.top + offset, bounds.left, bounds.left + bounds.width - 1),
    //   )
}
// Original TypeScript signature (returns SpatialSpan[]).
pub fn spatialPathSpans(_points: Vec<String /* readonly DiagramPoint */>) {
    // for (const [index, point] of points.entries()) {
    //     assertFiniteInteger(point.x, `points[${index}].x`)
    //     assertFiniteInteger(point.y, `points[${index}].y`)
    //     if (index > 0 && point.x !== points[index - 1]!.x && point.y !== points[index - 1]!.y) {
    //       throw new RangeError("Spatial paths must be orthogonal")
    //     }
    //   }
    //   const cells = new Map<number, Set<number>>()
    //   const add = (point: DiagramPoint): void => {
    //     const row = cells.get(point.y) ?? new Set<number>()
    //     row.add(point.x)
    //     cells.set(point.y, row)
    //   }
    //
    //   if (points.length === 1) add(points[0]!)
    //   for (const point of orthogonalPathPoints(points)) add(point)
    //
    //   return [...cells.entries()]
    //     .sort(([left], [right]) => left - right)
    //     .flatMap(([y, xs]) => {
    //       const sorted = [...xs].sort((left, right) => left - right)
    //       const [first, ...rest] = sorted
    //       if (first === undefined) return []
    //       const spans: SpatialSpan[] = []
    //       let start = first
    //       let end = first
    //       for (const x of rest) {
    //         if (x === end + 1) {
    //           end = x
    //           continue
    //         }
    //         spans.push(normalizedSpan(y, start, end))
    //         start = x
    //         end = x
    //       }
    //       spans.push(normalizedSpan(y, start, end))
    //       return spans
    //     })
}
// Original TypeScript signature (returns SpatialClaim).
pub fn spatialRectClaim(_id: String, _owner: String, _role: SpatialRole, _bounds: String /* Pick<DiagramBounds */, __left_____top_____width_____height__: String) {
    // return { id, owner, role, spans: spatialRectSpans(bounds) }
}
// Original TypeScript signature (returns SpatialClaim).
pub fn spatialPathClaim(_id: String, _owner: String, _role: String /* Extract<SpatialRole */, __boundary_____route__: String, _points: Vec<String /* readonly DiagramPoint */>) {
    // return { id, owner, role, spans: spatialPathSpans(points) }
}
#[derive(Debug, Clone, Default)]
pub struct SpatialIndex {
}

impl SpatialIndex {
    pub fn new(_claims: Vec<String /* readonly SpatialClaim */>) -> Self {
        Default::default()
    }

    // Original TypeScript signature (returns SpatialIndex).
    pub fn empty() {
        // static empty(): SpatialIndex {
        //     return new SpatialIndex([])
    }
    // Original TypeScript signature (returns SpatialIndex).
    pub fn add(____claims__readonly_SpatialClaim__: String) {
        // add(...claims: readonly SpatialClaim[]): SpatialIndex {
        //     return this.overlay(new SpatialIndex(claims))
    }
    // Original TypeScript signature (returns SpatialIndex).
    pub fn overlay(_other: SpatialIndex) {
        // overlay(other: SpatialIndex): SpatialIndex {
        //     const claims = new Map(this.claims.map((claim) => [claim.id, claim]))
        //     for (const claim of other.claims) {
        //       const existing = claims.get(claim.id)
        //       if (existing && !sameClaim(existing, claim)) throw new Error(`Conflicting spatial claim id: ${claim.id}`)
        //       claims.set(claim.id, claim)
        //     }
        //     return new SpatialIndex([...claims.values()].sort(compareClaims))
    }
    // Original TypeScript signature (returns SpatialConflict[]).
    pub fn conflicts(_moving: SpatialClaim, _policy: String /* SpatialCollisionPolicy = {} */) {
        // conflicts(moving: SpatialClaim, policy: SpatialCollisionPolicy = {
    }
    // Original TypeScript signature (returns boolean).
    pub fn isFree(_claim: SpatialClaim, _policy: String /* SpatialCollisionPolicy = {} */) {
        // isFree(claim: SpatialClaim, policy: SpatialCollisionPolicy = {
    }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function normalizedSpan(y: number, fromX: number, toX: number): SpatialSpan {
  return { y, fromX: Math.min(fromX, toX), toX: Math.max(fromX, toX) }
}

function assertFiniteInteger(value: number, name: string): void {
  if (!Number.isFinite(value) || !Number.isInteger(value)) throw new RangeError(`${name} must be a finite integer`)
}









function compareClaims(left: SpatialClaim, right: SpatialClaim): number {
  return left.id < right.id ? -1 : left.id > right.id ? 1 : 0
}

function sameClaim(left: SpatialClaim, right: SpatialClaim): boolean {
  return (
    left.id === right.id &&
    left.owner === right.owner &&
    left.role === right.role &&
    left.spans.length === right.spans.length &&
    left.spans.every(
      (span, index) =>
        span.y === right.spans[index]!.y &&
        span.fromX === right.spans[index]!.fromX &&
        span.toX === right.spans[index]!.toX,
    )
  )
}

function pointIsContact(point: DiagramPoint, existing: SpatialClaim, contacts: readonly SpatialContact[]): boolean {
  return contacts.some(
    (contact) =>
      contact.owner === existing.owner &&
      contact.points.some((candidate) => candidate.x === point.x && candidate.y === point.y),
  )
}

function rolesMayOverlap(moving: SpatialClaim, existing: SpatialClaim): boolean {
  if (moving.owner === existing.owner) return true
  return moving.role === "route" && existing.role === "route"
}

function normalizeClearance(clearance: number | SpatialClearance | undefined): SpatialClearance {
  const x = typeof clearance === "number" ? clearance : (clearance?.x ?? 0)
  const y = typeof clearance === "number" ? clearance : (clearance?.y ?? 0)
  assertFiniteInteger(x, "clearance.x")
  assertFiniteInteger(y, "clearance.y")
  if (x < 0 || y < 0) throw new RangeError("Spatial clearance cannot be negative")
  return { x, y }
}

function inflateSpan(span: SpatialSpan, clearance: SpatialClearance): SpatialSpan {
  return { y: span.y, fromX: span.fromX - clearance.x, toX: span.toX + clearance.x }
}"#;

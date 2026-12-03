//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/state/routing.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { BorderChars } from "@romatui/core"
//   import { diagramLineGlyph } from "../core/drawing.js"
//   import { orthogonalPathPoints, type DiagramDirection } from "../core/geometry.js"
//   import { SpatialIndex, spatialPathClaim, spatialRectClaim } from "../core/spatial.js"
//   import { diagramTextWidth, splitDiagramLines } from "../core/text.js"
//   import type { StateDiagramBoxBounds as BoxBounds, StateDiagramNoteBounds } from "./layout.js"
//   import { stateDiagramNoteConnector } from "./note.js"
//   import {
//   import type { StateDiagram, StateDiagramState, StateDiagramTransition } from "./types.js"
//   import { isHiddenCompositeMarker, type StateVisibleDiagram, type StateVisibleTransition } from "./visible-model.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type StateTransitionRoutePlan = String /* | (StateTransitionRoutePlanBase & { kind: "self" */; // original: type StateTransitionRoutePlan = | (StateTransitionRoutePlanBase & { kind: "self"
pub type StateTransitionPathPoint = String /* readonly [number, number] */; // original: type StateTransitionPathPoint = readonly [number, number]
pub type StateTransitionRenderCell = String /* StateTransitionRenderCellBase &
  ({ char: string */; // original: type StateTransitionRenderCell = StateTransitionRenderCellBase &
  ({ char: string
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StateTransitionRenderLabel {
    pub x: f64,
    pub y: f64,
    pub lines: Vec<String /* readonly string */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StateTransitionRenderPlan {
    pub route: StateTransitionRoutePlan,
    pub cells: Vec<String /* readonly StateTransitionRenderCell */>,
    pub path: Vec<String /* readonly StateTransitionPathPoint */>,
    pub label: Option<StateTransitionRenderLabel>,
    pub pathRepaired: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StateTransitionRenderOptions {
    pub feedbackTopY: Option<f64>,
    pub noteBounds: Option<Vec<String /* readonly StateDiagramNoteBounds */>>,
    pub repairRoutes: Option<bool>,
    pub searchBudget: Option<StateSearchBudget>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StateTransitionJunctionPlan {
    pub state: StateDiagramState,
    pub bounds: BoxBounds,
    pub connections: String /* ReadonlySet<DiagramDirection> */,
    pub transitions: Vec<String /* readonly StateVisibleTransition */>,
    pub kind: String /* "choice" | "hidden-composite-marker" */,
}
// Original TypeScript signature (returns ).
pub fn measureStateTransitionLabel(_label: String) {
    // lines: string[]; width: number; height: number
}
// Original TypeScript signature (returns boolean).
pub fn hasReverseTransition(_diagram: StateDiagram, _transition: StateDiagramTransition) {
    // return diagram.transitions.some((other) => other.from === transition.to && other.to === transition.from)
}
// Original TypeScript signature (returns boolean).
pub fn isStateHorizontalFeedback(_diagram: String /* Pick<StateDiagram */, __direction__: String, _from: BoxBounds, _to: BoxBounds) {
    // if (diagram.direction === "RL") return to.centerX > from.centerX
    //   return to.centerX < from.centerX
}
// Original TypeScript signature (returns StateTransitionRoutePlan[]).
pub fn createStateTransitionRoutePlans(_diagram: StateVisibleDiagram, _bounds: String /* ReadonlyMap<string */, _BoxBounds_: String, _feedbackLaneY: f64, _feedbackTopY: f64) {
    // const statesById = new Map(diagram.states.map((state) => [state.id, state]))
    //   const endpointOccurrences = new Map<string, number>()
    //   const selfOccurrences = new Map<string, number>()
    //   const parallelLaneGap = Math.max(
    //     3,
    //     ...diagram.transitions.map((transition) => measureStateTransitionLabel(transition.label).height + 2),
    //   )
    //   let nextSideRailX = Math.max(0, ...[...bounds.values()].map((bound) => bound.left + bound.width)) + 3
    //   const sideRailLanes = new Map<string, number>()
    //   const feedbackAllocations = createFeedbackAllocations(diagram, bounds, feedbackLaneY, parallelLaneGap, feedbackTopY)
    //   let nextBottomRailY =
    //     Math.max(
    //       feedbackLaneY - parallelLaneGap,
    //       ...[...feedbackAllocations.values()]
    //         .filter((allocation) => allocation.side === "bottom")
    //         .map((allocation) => allocation.railY),
    //     ) + parallelLaneGap
    //   const allocateSideRail = (transition: StateVisibleTransition): number => {
    //     const compositeId = innermostCommonComposite(diagram, transition)
    //     const composite = compositeId ? bounds.get(compositeId) : undefined
    //     if (compositeId && composite) {
    //       const lane = sideRailLanes.get(compositeId) ?? 0
    //       sideRailLanes.set(compositeId, lane + 1)
    //       const descendantRight = Math.max(
    //         composite.left + 1,
    //         ...diagram.states.flatMap((state) => {
    //           if (!containingCompositeIds(diagram, state.id).includes(compositeId)) return []
    //           const bound = bounds.get(state.id)
    //           return bound ? [bound.left + bound.width] : []
    //         }),
    //       )
    //       return Math.min(descendantRight + 2 + lane * 3, composite.left + composite.width - 2)
    //     }
    //     const railX = nextSideRailX
    //     nextSideRailX += 3
    //     return railX
    //   }
    //   const allocateBottomRail = (): number => {
    //     const railY = nextBottomRailY
    //     nextBottomRailY += parallelLaneGap
    //     return railY
    //   }
    //
    //   return diagram.transitions.flatMap((transition): StateTransitionRoutePlan[] => {
    //     const from = bounds.get(transition.from)
    //     const to = bounds.get(transition.to)
    //     if (!from || !to) return []
    //
    //     const targetState = statesById.get(transition.to)
    //     const targetIsChoice = targetState?.kind === "choice"
    //     const targetIsHiddenMarker = isHiddenCompositeMarker(targetState)
    //     const base = { transition, from, to, targetIsChoice, targetIsHiddenMarker }
    //     const sideParallel = (): StateTransitionRoutePlan => {
    //       const railX = allocateSideRail(transition)
    //       return {
    //         ...base,
    //         kind: "side-parallel",
    //         railX,
    //         targetApproach: sideParallelTargetApproach(diagram, transition, from, to, bounds, railX),
    //       }
    // // ... (truncated 126 lines)
}
// Original TypeScript signature (returns StateTransitionRenderPlan[]).
pub fn createStateTransitionRenderPlans(_diagram: StateVisibleDiagram, _bounds: String /* ReadonlyMap<string */, _BoxBounds_: String, _feedbackLaneY: f64, _options: String /* StateTransitionRenderOptions = {} */) {
    // const noteBounds = options.noteBounds ?? []
    //   const budget = options.searchBudget ?? createStateSearchBudget()
    //   const plans = createStateTransitionRoutePlans(diagram, bounds, feedbackLaneY, options.feedbackTopY).map(
    //     createStateTransitionRenderPlan,
    //   )
    //   if (options.repairRoutes === false) return placeStateTransitionLabels(plans, diagram, bounds, noteBounds)
    //   const baseObstacles = transitionObstacles(diagram, bounds, noteBounds)
    //   const repaired: StateTransitionRenderPlan[] = []
    //   for (const [index, plan] of plans.entries()) {
    //     const disjoint = repaired.filter((previous) => transitionsHaveDisjointEndpoints(previous, plan))
    //     const routeObstacles = repaired.filter(
    //       (previous) => disjoint.includes(previous) || transitionsAreReciprocal(previous, plan),
    //     )
    //     const routeSpace = createStateSearchSpace(
    //       baseObstacles.add(
    //         ...routeObstacles.map((previous, previousIndex) =>
    //           spatialPathClaim(
    //             `transition:${index}:obstacle:${previousIndex}`,
    //             `transition:${index}:obstacle:${previousIndex}`,
    //             "route",
    //             previous.path.map(([x, y]) => ({ x, y })),
    //           ),
    //         ),
    //       ),
    //     )
    //     repaired.push(
    //       bodySafeTransitionPlan(
    //         plan,
    //         diagram,
    //         bounds,
    //         noteBounds,
    //         routeSpace,
    //         budget,
    //         disjoint.some((previous) => pathsIntersect(previous.path, plan.path)),
    //       ),
    //     )
    //   }
    //   return placeStateTransitionLabels(repaired, diagram, bounds, noteBounds)
}
// Original TypeScript signature (returns StateTransitionJunctionPlan[]).
pub fn createStateTransitionJunctionPlans(_diagram: StateVisibleDiagram, _bounds: String /* ReadonlyMap<string */, _BoxBounds_: String, _renderPlans: Vec<String /* readonly StateTransitionRenderPlan */>) {
    // const renderPlanByTransition = new Map(renderPlans.map((plan) => [plan.route.transition, plan]))
    //   return diagram.states.flatMap((state): StateTransitionJunctionPlan[] => {
    //     const kind =
    //       state.kind === "choice" ? "choice" : isHiddenCompositeMarker(state) ? "hidden-composite-marker" : undefined
    //     if (!kind) return []
    //     const stateBounds = bounds.get(state.id)
    //     if (!stateBounds) return []
    //
    //     const connections = new Set<DiagramDirection>()
    //     const transitions: StateVisibleTransition[] = []
    //     for (const transition of diagram.transitions) {
    //       const renderPlan = renderPlanByTransition.get(transition)
    //       let connected = false
    //       if (transition.to === state.id) {
    //         const junction = renderPlan?.path.at(-1)
    //         const neighbor = renderPlan?.path.at(-2)
    //         if (junction && neighbor) connections.add(connectionDirection(junction, neighbor))
    //         connected = true
    //       }
    //       if (transition.from === state.id) {
    //         const neighbor = renderPlan?.path[0]
    //         if (neighbor) connections.add(connectionDirection([stateBounds.left, stateBounds.top], neighbor))
    //         connected = true
    //       }
    //       if (connected) transitions.push(transition)
    //     }
    //
    //     return [{ state, bounds: stateBounds, connections, transitions, kind }]
    //   })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"interface StateTransitionRoutePlanBase {
  transition: StateVisibleTransition
  from: BoxBounds
  to: BoxBounds
  targetIsChoice: boolean
  targetIsHiddenMarker: boolean
}

 lane: number })
  | (StateTransitionRoutePlanBase & { kind: "horizontal-forward"; leftToRight: boolean })
  | (StateTransitionRoutePlanBase & { kind: "bottom-feedback"; railY: number; approachX: number })
  | (StateTransitionRoutePlanBase & { kind: "top-feedback"; railY: number })
  | (StateTransitionRoutePlanBase & { kind: "bottom-parallel"; railY: number; approachX: number })
  | (StateTransitionRoutePlanBase & { kind: "vertical-elbow"; hasReverse: boolean; offsetConnector: boolean })
  | (StateTransitionRoutePlanBase & {
      kind: "side-parallel"
      railX: number
      targetApproach?: "top" | "bottom"
    })
  | (StateTransitionRoutePlanBase & { kind: "vertical" })

interface StateTransitionRenderCellBase {
  x: number
  y: number
}

 arrowDirection?: never } | { char?: never; arrowDirection: DiagramDirection })









interface StateTransitionRenderBuilder {
  route: StateTransitionRoutePlan
  cells: StateTransitionRenderCell[]
  path: StateTransitionPathPoint[]
  label?: StateTransitionRenderLabel
}

 {
  if (!label) return { lines: [], width: 0, height: 0 }
  const lines = splitDiagramLines(label)
  return { lines, width: Math.max(...lines.map(diagramTextWidth)), height: lines.length }
}





interface FeedbackAllocation {
  side: "bottom" | "top"
  railY: number
}

interface AllocatedFeedbackInterval extends FeedbackAllocation {
  left: number
  right: number
  lane: number
}

interface FeedbackInterval {
  transition: StateVisibleTransition
  left: number
  right: number
  side?: "bottom" | "top"
}

function feedbackIntervalsOverlap(
  left: { left: number; right: number },
  right: { left: number; right: number },
): boolean {
  return left.left <= right.right && right.left <= left.right
}

function feedbackIntervalsCross(
  left: { left: number; right: number },
  right: { left: number; right: number },
): boolean {
  return (
    (left.left < right.left && right.left < left.right && left.right < right.right) ||
    (right.left < left.left && left.left < right.right && right.right < left.right)
  )
}

function createFeedbackAllocations(
  diagram: StateVisibleDiagram,
  bounds: ReadonlyMap<string, BoxBounds>,
  feedbackLaneY: number,
  laneGap: number,
  feedbackTopY?: number,
): ReadonlyMap<StateVisibleTransition, FeedbackAllocation> {
  if (diagram.direction !== "LR" && diagram.direction !== "RL") return new Map()
  const allocations = new Map<StateVisibleTransition, FeedbackAllocation>()
  const sidedIntervals: Record<"bottom" | "top", FeedbackInterval[]> = { bottom: [], top: [] }
  const canonicalSides = new Map<string, "bottom" | "top">()
  const topLaneY = feedbackTopY ?? Math.min(...[...bounds.values()].map((bound) => bound.top)) - 3
  const intervals: FeedbackInterval[] = []

  for (const transition of diagram.transitions) {
    const from = bounds.get(transition.from)
    const to = bounds.get(transition.to)
    if (!from || !to || transition.from === transition.to || !isStateHorizontalFeedback(diagram, from, to)) continue
    if (from.centerY !== to.centerY && !(from.centerY > to.centerY)) continue

    intervals.push({ transition, left: Math.min(from.centerX, to.centerX), right: Math.max(from.centerX, to.centerX) })
  }

  for (const interval of intervals) {
    const endpointKey = `${interval.transition.from}\u0000${interval.transition.to}`
    const side =
      canonicalSides.get(endpointKey) ??
      (["bottom", "top"] as const).find(
        (candidate) => !sidedIntervals[candidate].some((existing) => feedbackIntervalsCross(existing, interval)),
      )
    if (!side) continue
    canonicalSides.set(endpointKey, side)
    interval.side = side
    sidedIntervals[side].push(interval)
  }

  for (const side of ["bottom", "top"] as const) {
    const occupied: AllocatedFeedbackInterval[] = []
    const intervalsByWidth = [...sidedIntervals[side]].sort(
      (left, right) => left.right - left.left - (right.right - right.left),
    )
    for (const interval of intervalsByWidth) {
      let lane = 0
      while (occupied.some((existing) => existing.lane === lane && feedbackIntervalsOverlap(existing, interval))) lane++
      const railY = side === "bottom" ? feedbackLaneY + lane * laneGap : topLaneY - lane * laneGap
      occupied.push({ ...interval, side, lane, railY })
      allocations.set(interval.transition, { side, railY })
    }
  }

  return allocations
}

function hasOpposingTopConnector(
  diagram: StateVisibleDiagram,
  transition: StateVisibleTransition,
  bounds: ReadonlyMap<string, BoxBounds>,
): boolean {
  const from = bounds.get(transition.from)
  const to = bounds.get(transition.to)
  if (!from || !to || from.centerY === to.centerY) return false

  const lowerId = from.centerY > to.centerY ? transition.from : transition.to
  const lower = bounds.get(lowerId)!
  const leavesLower = transition.from === lowerId
  return diagram.transitions.some((other) => {
    if (other === transition || (leavesLower ? other.to !== lowerId : other.from !== lowerId)) return false
    const otherFrom = bounds.get(other.from)
    const otherTo = bounds.get(other.to)
    if (!otherFrom || !otherTo || Math.max(otherFrom.centerY, otherTo.centerY) !== lower.centerY) return false
    if (other.from !== lowerId) return true
    return !(
      (diagram.direction === "LR" || diagram.direction === "RL") &&
      isStateHorizontalFeedback(diagram, otherFrom, otherTo)
    )
  })
}

function verticalCorridorCrossesUnrelatedState(
  diagram: StateVisibleDiagram,
  transition: StateVisibleTransition,
  from: BoxBounds,
  to: BoxBounds,
  bounds: ReadonlyMap<string, BoxBounds>,
): boolean {
  const top = Math.min(from.top + from.height, to.top + to.height)
  const bottom = Math.max(from.top - 1, to.top - 1)
  return diagram.states.some((state) => {
    if (state.id === transition.from || state.id === transit"#;

//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/state/layout.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { orthogonalPathPoints, translateDiagramBounds, type DiagramPoint } from "../core/geometry.js"
//   import { SpatialIndex, spatialPathClaim, spatialRectClaim } from "../core/spatial.js"
//   import { diagramTextWidth, measureDiagramTextBox, splitDiagramLines } from "../core/text.js"
//   import type { StateDiagramNoteConnector } from "./note.js"
//   import {
//   import {
//   import type {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct StateDiagramBoxBounds {
    pub id: String,
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
    pub centerX: f64,
    pub centerY: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StateDiagramLayout {
    pub bounds: String /* Map<string, StateDiagramBoxBounds> */,
    pub compositeBounds: String /* Map<string, StateDiagramBoxBounds> */,
    pub noteBounds: Vec<StateDiagramNoteBounds>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StateDiagramNoteBounds {
    pub note: StateDiagramNote,
    pub lines: Vec<String>,
    pub connector: Option<StateDiagramNoteConnector>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StateDiagramLayoutOptions {
    pub minStateGap: f64,
    pub searchBudget: Option<StateSearchBudget>,
}
pub fn translateStateDiagramLayout(_layout: StateDiagramLayout, _dx: f64, _dy: f64) {
    // shiftBounds(uniqueBounds(layout.bounds.values(), layout.compositeBounds.values(), layout.noteBounds), dx, dy)
}
// Original TypeScript signature (returns boolean).
pub fn separateExternalBoundsFromComposites(_diagram: StateDiagram, _layout: StateDiagramLayout) {
    // const statesById = new Map(diagram.states.map((state) => [state.id, state]))
    //   const compositesById = new Map(diagram.composites.map((composite) => [composite.id, composite]))
    //   let shifted = false
    //
    //   for (const composite of diagram.composites) {
    //     const compositeBound = layout.compositeBounds.get(composite.id)
    //     if (!compositeBound) continue
    //
    //     for (const state of diagram.states) {
    //       if (belongsToComposite(state.id, composite.id, statesById, compositesById)) continue
    //       const bound = layout.bounds.get(state.id)
    //       if (!bound || !boundsIntersect(bound, compositeBound)) continue
    //
    //       const dx = compositeBound.left + compositeBound.width + 4 - bound.left
    //       if (dx <= 0) continue
    //       const leftThreshold = bound.left
    //       const boundsToShift: StateDiagramBoxBounds[] = []
    //
    //       for (const candidate of diagram.states) {
    //         if (belongsToComposite(candidate.id, composite.id, statesById, compositesById)) continue
    //         const candidateBound = layout.bounds.get(candidate.id)
    //         if (candidateBound && candidateBound.left >= leftThreshold) boundsToShift.push(candidateBound)
    //       }
    //
    //       for (const candidate of diagram.composites) {
    //         if (candidate.id === composite.id || belongsToComposite(candidate.id, composite.id, statesById, compositesById))
    //           continue
    //         const candidateBound = layout.compositeBounds.get(candidate.id)
    //         if (candidateBound && candidateBound.left >= leftThreshold) boundsToShift.push(candidateBound)
    //       }
    //
    //       for (const noteBound of layout.noteBounds) {
    //         const target = layout.bounds.get(noteBound.note.target)
    //         if (target && boundsToShift.includes(target)) boundsToShift.push(noteBound)
    //       }
    //
    //       shiftBounds(uniqueBounds(boundsToShift), dx, 0)
    //       shifted = true
    //     }
    //   }
    //   return shifted
}
// Original TypeScript signature (returns StateDiagramLayout).
pub fn createStateDiagramLayout(_diagram: StateDiagram, _options: StateDiagramLayoutOptions) {
    // const budget = options.searchBudget ?? createStateSearchBudget()
    //   if (diagram.direction === "LR" || diagram.direction === "RL") {
    //     return finalizeLayout(diagram, createHorizontalLayout(diagram, options), budget)
    //   }
    //
    //   const ranks = computeRanks(diagram)
    //   const maxRank = Math.max(0, ...ranks.values())
    //   const byRank = new Map<number, StateDiagramState[]>()
    //   for (const state of diagram.states) {
    //     const rank = diagram.direction === "BT" ? maxRank - (ranks.get(state.id) ?? 0) : (ranks.get(state.id) ?? 0)
    //     const list = byRank.get(rank) ?? []
    //     list.push(state)
    //     byRank.set(rank, list)
    //   }
    //
    //   const rankKeys = [...byRank.keys()].sort((a, b) => a - b)
    //   const sizes = new Map(diagram.states.map((state) => [state.id, stateSize(state)]))
    //   const bounds = new Map<string, StateDiagramBoxBounds>()
    //   const outgoingLabelRows = new Map<string, number>()
    //   const selfTransitionCounts = new Map<string, number>()
    //   for (const transition of diagram.transitions) {
    //     const rows = measureStateTransitionLabel(transition.label).height
    //     outgoingLabelRows.set(transition.from, Math.max(outgoingLabelRows.get(transition.from) ?? 0, rows))
    //     if (transition.from === transition.to) {
    //       selfTransitionCounts.set(transition.from, (selfTransitionCounts.get(transition.from) ?? 0) + 1)
    //     }
    //   }
    //
    //   const singleColumnCenter = Math.max(
    //     0,
    //     ...rankKeys.flatMap((rank) => {
    //       const states = byRank.get(rank)!
    //       return states.length === 1 ? [Math.floor(sizes.get(states[0]!.id)!.width / 2)] : []
    //     }),
    //   )
    //   let y = 0
    //   for (const rank of rankKeys) {
    //     const states = byRank.get(rank)!
    //     const rowHeight = Math.max(...states.map((state) => sizes.get(state.id)!.height))
    //     let x = 0
    //     for (const state of states) {
    //       const size = sizes.get(state.id)!
    //       const top = y + Math.floor((rowHeight - size.height) / 2)
    //       const left = states.length === 1 ? singleColumnCenter - Math.floor(size.width / 2) : x
    //       bounds.set(state.id, {
    //         id: state.id,
    //         left,
    //         top,
    //         width: size.width,
    //         height: size.height,
    //         centerX: left + Math.floor(size.width / 2),
    //         centerY: top + Math.floor(size.height / 2),
    //       })
    //       x += size.width + options.minStateGap + 8
    //     }
    //     const labelRows = states.reduce((rows, state) => Math.max(rows, outgoingLabelRows.get(state.id) ?? 0), 0)
    //     const selfTransitionRows = states.reduce(
    //       (rows, state) => Math.max(rows, (selfTransitionCounts.get(state.id) ?? 0) * 3 + 1),
    //       0,
    //     )
    // // ... (truncated 5 lines)
}
pub fn expandCompositeBoundsForFeedback(_diagram: StateDiagram, _bounds: String /* Map<string */, _StateDiagramBoxBounds_: String, _compositeBounds: String /* Map<string */, _StateDiagramBoxBounds_: String, _feedbackLaneY: f64) {
    // if (diagram.direction !== "LR" && diagram.direction !== "RL") return
    //
    //   const statesById = new Map(diagram.states.map((state) => [state.id, state]))
    //   const compositesById = new Map(diagram.composites.map((composite) => [composite.id, composite]))
    //
    //   for (const composite of diagram.composites) {
    //     const compositeBound = compositeBounds.get(composite.id)
    //     if (!compositeBound) continue
    //
    //     const hasInternalFeedback = diagram.transitions.some((transition) => {
    //       if (!belongsToComposite(transition.from, composite.id, statesById, compositesById)) return false
    //       if (!belongsToComposite(transition.to, composite.id, statesById, compositesById)) return false
    //       const from = bounds.get(transition.from)
    //       const to = bounds.get(transition.to)
    //       return Boolean(from && to && isStateHorizontalFeedback(diagram, from, to))
    //     })
    //     if (!hasInternalFeedback) continue
    //
    //     const bottom = Math.max(compositeBound.top + compositeBound.height, feedbackLaneY + 2)
    //     compositeBound.height = bottom - compositeBound.top
    //     compositeBound.centerY = compositeBound.top + Math.floor(compositeBound.height / 2)
    //   }
}
pub fn expandCompositeBoundsForInternalTransitions(_diagram: StateDiagram, _compositeBounds: String /* Map<string */, _StateDiagramBoxBounds_: String, _transitionPlans: Vec<String /* readonly StateTransitionRenderPlan */>) {
    // const statesById = new Map(diagram.states.map((state) => [state.id, state]))
    //   const compositesById = new Map(diagram.composites.map((composite) => [composite.id, composite]))
    //
    //   for (const composite of diagram.composites) {
    //     const bound = compositeBounds.get(composite.id)
    //     if (!bound) continue
    //     const internalPlans = transitionPlans.filter(
    //       (plan) =>
    //         belongsToComposite(plan.route.transition.from, composite.id, statesById, compositesById) &&
    //         belongsToComposite(plan.route.transition.to, composite.id, statesById, compositesById),
    //     )
    //     const occupied = internalPlans.flatMap((plan) => [
    //       ...plan.cells.map((cell) => ({ x: cell.x, y: cell.y })),
    //       ...(plan.label
    //         ? plan.label.lines.flatMap((line, row) =>
    //             Array.from({ length: diagramTextWidth(line) }, (_, column) => ({
    //               x: plan.label!.x + column,
    //               y: plan.label!.y + row,
    //             })),
    //           )
    //         : []),
    //     ])
    //     if (occupied.length === 0) continue
    //
    //     const left = Math.min(bound.left, Math.min(...occupied.map((point) => point.x)) - 1)
    //     const top = Math.min(bound.top, Math.min(...occupied.map((point) => point.y)) - 1)
    //     const right = Math.max(bound.left + bound.width, Math.max(...occupied.map((point) => point.x)) + 2)
    //     const bottom = Math.max(bound.top + bound.height, Math.max(...occupied.map((point) => point.y)) + 2)
    //     bound.left = left
    //     bound.top = top
    //     bound.width = right - left
    //     bound.height = bottom - top
    //     bound.centerX = bound.left + Math.floor(bound.width / 2)
    //     bound.centerY = bound.top + Math.floor(bound.height / 2)
    //   }
    //
    //   enforceCompositeMargins(diagram, compositeBounds)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const MAX_STRICT_NOTE_PLACEMENTS = 24









function computeRanks(diagram: StateDiagram): Map<string, number> {
  const ranks = new Map<string, number>()
  const outgoing = new Map<string, string[]>()
  for (const transition of diagram.transitions) {
    const list = outgoing.get(transition.from) ?? []
    list.push(transition.to)
    outgoing.set(transition.from, list)
  }

  const first = diagram.states.find((state) => state.kind === "start")?.id ?? diagram.states[0]?.id
  if (!first) return ranks
  ranks.set(first, 0)
  const queue = [first]
  while (queue.length > 0) {
    const id = queue.shift()!
    const rank = ranks.get(id) ?? 0
    for (const to of outgoing.get(id) ?? []) {
      const nextRank = rank + 1
      if ((ranks.get(to) ?? Number.POSITIVE_INFINITY) <= nextRank) continue
      ranks.set(to, nextRank)
      queue.push(to)
    }
  }

  for (const state of diagram.states) {
    if (!ranks.has(state.id)) ranks.set(state.id, ranks.size)
  }
  return ranks
}

function outgoingTransitions(diagram: StateDiagram): Map<string, StateDiagramTransition[]> {
  const outgoing = new Map<string, StateDiagramTransition[]>()
  for (const transition of diagram.transitions) {
    const list = outgoing.get(transition.from) ?? []
    list.push(transition)
    outgoing.set(transition.from, list)
  }
  return outgoing
}

function reaches(
  outgoing: ReadonlyMap<string, readonly StateDiagramTransition[]>,
  from: string,
  target: string,
): boolean {
  const visited = new Set<string>()
  const stack = [from]
  while (stack.length > 0) {
    const id = stack.pop()!
    if (id === target) return true
    if (visited.has(id)) continue
    visited.add(id)
    for (const transition of outgoing.get(id) ?? []) stack.push(transition.to)
  }
  return false
}

function computeMainPath(diagram: StateDiagram): string[] {
  const outgoing = outgoingTransitions(diagram)
  const statesById = new Map(diagram.states.map((state) => [state.id, state]))
  const start = diagram.states.find((state) => state.kind === "start")?.id ?? diagram.states[0]?.id
  if (!start) return []

  const path = [start]
  const visited = new Set(path)
  let current = start
  while (true) {
    const candidates = (outgoing.get(current) ?? []).filter((transition) => !visited.has(transition.to))
    if (candidates.length === 0) break
    const next =
      candidates.find((transition) => statesById.get(transition.to)?.kind === "end") ??
      candidates.find((transition) => !reaches(outgoing, transition.to, current)) ??
      candidates.find((transition) => !hasReverseTransition(diagram, transition)) ??
      candidates.find((transition) => {
        const fromParent = statesById.get(current)?.parentId
        const toParent = statesById.get(transition.to)?.parentId
        return Boolean(fromParent && toParent && fromParent !== toParent)
      }) ??
      (candidates.length === 1 ? candidates[0] : undefined)
    if (!next) break
    path.push(next.to)
    visited.add(next.to)
    current = next.to
  }

  return path
}

function stateSize(state: StateDiagramState): { width: number; height: number; lines: string[] } {
  if (state.kind !== "state") return { width: 1, height: 1, lines: [state.label] }
  return measureDiagramTextBox(state.label, { paddingX: 2, paddingY: 1 })
}

function noteLines(note: StateDiagramNote): string[] {
  const lines = note.lines.flatMap(splitDiagramLines).map((line) => line.trim())
  return lines.length > 0 ? lines : [""]
}

function noteSize(note: StateDiagramNote): { width: number; height: number; lines: string[] } {
  const lines = noteLines(note)
  const innerWidth = Math.max(...lines.map(diagramTextWidth), 1)
  return { width: innerWidth + 4, height: lines.length + 2, lines }
}

function emptyLayout(
  bounds: Map<string, StateDiagramBoxBounds>,
  sizes: Map<string, { width: number; height: number; lines: string[] }>,
): StateDiagramLayout {
  return { bounds, sizes, compositeBounds: new Map(), noteBounds: [] }
}

function isNoteBound(bound: StateDiagramBoxBounds): bound is StateDiagramNoteBounds {
  return "note" in bound
}

function shiftBounds(bounds: Iterable<StateDiagramBoxBounds>, dx: number, dy: number): void {
  for (const bound of bounds) {
    translateDiagramBounds(bound, dx, dy)
    if (!isNoteBound(bound) || !bound.connector) continue
    bound.connector = {
      connectorY: bound.connector.connectorY + dy,
      points: bound.connector.points.map((point) => ({ x: point.x + dx, y: point.y + dy })),
    }
  }
}



function uniqueBounds(...bounds: Iterable<StateDiagramBoxBounds>[]): StateDiagramBoxBounds[] {
  return [...new Set(bounds.flatMap((group) => [...group]))]
}

function normalizeLayout(layout: StateDiagramLayout): void {
  const allBounds = uniqueBounds(layout.bounds.values(), layout.compositeBounds.values(), layout.noteBounds)
  if (allBounds.length === 0) return
  const connectorPoints = layout.noteBounds.flatMap((bound) => bound.connector?.points ?? [])
  const minX = Math.min(0, ...allBounds.map((bound) => bound.left), ...connectorPoints.map((point) => point.x))
  const minY = Math.min(0, ...allBounds.map((bound) => bound.top), ...connectorPoints.map((point) => point.y))
  if (minX === 0 && minY === 0) return
  shiftBounds(allBounds, -minX, -minY)
}

function addCompositeBounds(diagram: StateDiagram, layout: StateDiagramLayout): void {
  const statesByParent = new Map<string, string[]>()
  const compositesByParent = new Map<string, StateDiagramCompositeState[]>()
  for (const state of diagram.states) {
    if (!state.parentId) continue
    const states = statesByParent.get(state.parentId) ?? []
    states.push(state.id)
    statesByParent.set(state.parentId, states)
  }
  for (const composite of diagram.composites) {
    if (!composite.parentId) continue
    const composites = compositesByParent.get(composite.parentId) ?? []
    composites.push(composite)
    compositesByParent.set(composite.parentId, composites)
  }

  const addComposite = (composite: StateDiagramCompositeStat"#;

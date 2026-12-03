//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/flowchart/layout.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { diagramTextWidth, measureDiagramTextBox, splitDiagramLines } from "../core/text.js"
//   import {
//   import type { FlowchartDiagramRenderOptions } from "./options.js"
//   import { avoidFlowchartFrameBorders, flowchartSourceConnector, routeFlowchartEdges } from "./routing.js"
//   import type {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DEFAULT_MIN_NODE_GAP: i64 = 5;
pub const DEFAULT_MIN_BRANCH_LABEL_GAP: i64 = 12;
pub const DEFAULT_MIN_RANK_GAP: i64 = 7;
pub const DEFAULT_MIN_VERTICAL_RANK_GAP: i64 = 4;
pub const COMPACT_MIN_RANK_GAP: i64 = 4;
pub const COMPACT_MIN_VERTICAL_RANK_GAP: i64 = 2;
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FlowchartLayout {
    pub diagram: FlowchartDiagram,
    pub bounds: String /* Map<string, FlowchartNodeBounds> */,
    pub routes: Vec<FlowchartEdgeRoute>,
    pub subgraphBounds: String /* Map<string, FlowchartSubgraphBounds> */,
    pub width: f64,
    pub height: f64,
}
// Original TypeScript signature (returns number).
pub fn visualLength(_value: String) {
    // return diagramTextWidth(value)
}
// Original TypeScript signature (returns number).
pub fn normalizePositiveInt(_value: f64, _fallback: f64) {
    // if (value === undefined || !Number.isFinite(value)) return fallback
    //   return Math.max(1, Math.trunc(value))
}
// Original TypeScript signature (returns FlowchartLayout).
pub fn layoutFlowchartDiagram(_sourceDiagram: FlowchartDiagram, _options: String /* FlowchartDiagramRenderOptions = {} */) {
    // const direction = options.direction ?? sourceDiagram.direction
    //   const layout = layoutFlowchartWithDirection(sourceDiagram, options, direction)
    //   const maxWidth = options.layoutMaxWidth
    //   if (!isHorizontalDirection(direction) || maxWidth === undefined || !Number.isFinite(maxWidth)) return layout
    //   if (layout.width <= Math.max(1, Math.trunc(maxWidth))) return layout
    //
    //   return layoutFlowchartWithDirection(sourceDiagram, options, direction === "RL" ? "BT" : "TD", true)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const DEFAULT_MAX_UNLABELED_RANK_WIDTH = 120
const SUBGRAPH_PADDING_X = 2
const SUBGRAPH_PADDING_TOP = 1
const SUBGRAPH_PADDING_BOTTOM = 1
const MIN_SUBGRAPH_VERTICAL_EDGE_GAP = 3
const MIN_SUBGRAPH_HORIZONTAL_EDGE_GAP = 4



type FlowchartBounds = Pick<FlowchartSubgraphBounds, "left" | "top" | "width" | "height" | "centerX" | "centerY">

function endpointRankSpan(
  diagram: FlowchartDiagram,
  edge: FlowchartEdge,
  normalizedRanks: ReadonlyMap<string, number>,
  nodeIds: ReadonlySet<string>,
):
  | { startRank: number; endRank: number; hasSubgraphEndpoint: boolean; unsharedSubgraphs: FlowchartSubgraph[] }
  | undefined {
  const fromRanks = (nodeIds.has(edge.from) ? [edge.from] : [...collectSubgraphNodeIds(diagram, edge.from)]).flatMap(
    (id) => {
      const rank = normalizedRanks.get(id)
      return rank === undefined ? [] : [rank]
    },
  )
  const toRanks = (nodeIds.has(edge.to) ? [edge.to] : [...collectSubgraphNodeIds(diagram, edge.to)]).flatMap((id) => {
    const rank = normalizedRanks.get(id)
    return rank === undefined ? [] : [rank]
  })
  if (fromRanks.length === 0 || toRanks.length === 0) return undefined
  const forwardStart = Math.max(...fromRanks)
  const forwardEnd = Math.min(...toRanks)
  const reverseStart = Math.max(...toRanks)
  const reverseEnd = Math.min(...fromRanks)
  const span =
    forwardStart < forwardEnd
      ? { startRank: forwardStart, endRank: forwardEnd }
      : reverseStart < reverseEnd
        ? { startRank: reverseStart, endRank: reverseEnd }
        : undefined
  if (!span) return undefined

  const hasSubgraphEndpoint = !nodeIds.has(edge.from) || !nodeIds.has(edge.to)
  const subgraphs = diagram.subgraphs ?? []
  const unsharedSubgraphs = hasSubgraphEndpoint
    ? subgraphs.filter((subgraph) => {
        const containsFrom = subgraph.id === edge.from || subgraphContainsEndpoint(diagram, subgraph, edge.from)
        const containsTo = subgraph.id === edge.to || subgraphContainsEndpoint(diagram, subgraph, edge.to)
        return containsFrom !== containsTo
      })
    : []
  return { ...span, hasSubgraphEndpoint, unsharedSubgraphs }
}

function ensureRankSpanGap(gaps: number[], startIndex: number, endIndex: number, required: number): void {
  const low = Math.min(startIndex, endIndex)
  const high = Math.max(startIndex, endIndex)
  if (low === high) return
  if (high - low === 1) {
    gaps[low] = Math.max(gaps[low]!, required)
    return
  }
  const current = gaps.slice(low, high).reduce((sum, gap) => sum + gap, 0)
  if (current < required) gaps[high - 1] = gaps[high - 1]! + (required - current)
}

function horizontalRankGaps(
  diagram: FlowchartDiagram,
  normalizedRanks: ReadonlyMap<string, number>,
  rankKeys: readonly number[],
  fallback: number,
): number[] {
  const gaps = Array.from({ length: Math.max(0, rankKeys.length - 1) }, () => fallback)
  const rankIndexes = new Map(rankKeys.map((rank, index) => [rank, index]))
  const nodeIds = new Set(diagram.nodes.map((node) => node.id))

  for (const edge of diagram.edges) {
    if (edge.orderOnly) continue
    const hasSubgraphEndpoint = !nodeIds.has(edge.from) || !nodeIds.has(edge.to)
    if (!edge.label && !hasSubgraphEndpoint) continue

    if (!hasSubgraphEndpoint) {
      const fromIndex = rankIndexes.get(normalizedRanks.get(edge.from) ?? -1)
      const toIndex = rankIndexes.get(normalizedRanks.get(edge.to) ?? -1)
      if (fromIndex === undefined || toIndex === undefined || fromIndex === toIndex) continue
      const labelGap = flowchartHorizontalLabelRankGap(flowchartLabelWidth(edge.label, visualLength))
      for (let index = Math.min(fromIndex, toIndex); index < Math.max(fromIndex, toIndex); index++) {
        gaps[index] = Math.max(gaps[index]!, labelGap)
      }
      continue
    }

    const span = endpointRankSpan(diagram, edge, normalizedRanks, nodeIds)
    if (!span) continue
    const startIndex = rankIndexes.get(span.startRank)
    const endIndex = rankIndexes.get(span.endRank)
    if (startIndex === undefined || endIndex === undefined) continue
    const padding = span.unsharedSubgraphs.length * SUBGRAPH_PADDING_X
    const clearance = edge.label
      ? Math.max(
          MIN_SUBGRAPH_HORIZONTAL_EDGE_GAP,
          flowchartHorizontalLabelRankGap(flowchartLabelWidth(edge.label, visualLength)),
        )
      : MIN_SUBGRAPH_HORIZONTAL_EDGE_GAP
    ensureRankSpanGap(gaps, startIndex, endIndex, padding + clearance)
  }

  return gaps
}

function verticalRankGaps(
  diagram: FlowchartDiagram,
  normalizedRanks: ReadonlyMap<string, number>,
  rankKeys: readonly number[],
  fallback: number,
): number[] {
  const gaps = Array.from({ length: Math.max(0, rankKeys.length - 1) }, () => fallback)
  const rankIndexes = new Map(rankKeys.map((rank, index) => [rank, index]))
  const nodeIds = new Set(diagram.nodes.map((node) => node.id))

  for (const edge of diagram.edges) {
    if (edge.orderOnly) continue
    const hasSubgraphEndpoint = !nodeIds.has(edge.from) || !nodeIds.has(edge.to)
    if (!edge.label && !hasSubgraphEndpoint) continue

    if (!hasSubgraphEndpoint) {
      const fromIndex = rankIndexes.get(normalizedRanks.get(edge.from) ?? -1)
      const toIndex = rankIndexes.get(normalizedRanks.get(edge.to) ?? -1)
      if (fromIndex === undefined || toIndex === undefined || fromIndex === toIndex) continue
      const labelHeight = splitDiagramLines(edge.label).length
      for (let index = Math.min(fromIndex, toIndex); index < Math.max(fromIndex, toIndex); index++) {
        gaps[index] = Math.max(gaps[index]!, labelHeight + 2)
      }
      continue
    }

    const span = endpointRankSpan(diagram, edge, normalizedRanks, nodeIds)
    if (!span) continue
    const startIndex = rankIndexes.get(span.startRank)
    const endIndex = rankIndexes.get(span.endRank)
    if (startIndex === undefined || endIndex === undefined) continue
    const padding = span.unsharedSubgraphs.reduce(
      (sum, subgraph) => sum + Math.max(SUBGRAPH_PADDING_TOP, splitDiagramLines(subgraph.labe"#;

//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/sequence/placement.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { diagramTextWidth } from "../core/text.js"
//   import { normalizeSequenceMinParticipantGap } from "./options.js"
//   import type {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SequenceHorizontalBounds {
    pub leftX: f64,
    pub rightX: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SequenceParticipantPlacement {
    pub participant: SequenceParticipant,
    pub centerX: f64,
    pub headerLeftX: f64,
    pub headerRightX: f64,
    pub labelLines: Vec<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SequenceGroupPlacement {
    pub group: SequenceParticipantGroup,
    pub labelText: String,
    pub leftX: f64,
    pub rightX: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SequenceWallPlacement {
    pub bounds: SequenceHorizontalBounds,
    pub startY: f64,
    pub endY: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SequenceActivationPlacement {
    pub participant: String,
    pub centerX: f64,
    pub startY: f64,
    pub endY: f64,
    pub depth: f64,
}
pub type SequenceStepPlacement = String /* | { type: "note" */; // original: type SequenceStepPlacement = | { type: "note"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SequencePlacementPlan {
    pub width: f64,
    pub height: f64,
    pub rows: String /* { */,
    pub participantHeaderTopY: f64,
    pub participantHeaderY: f64,
    pub participantRuleY: f64,
    pub lifelineStartY: f64,
    pub lifelineEndY: f64,
    pub participants: Vec<SequenceParticipantPlacement>,
    pub groups: Vec<SequenceGroupPlacement>,
    pub activations: Vec<SequenceActivationPlacement>,
    pub steps: Vec<SequenceStepPlacement>,
}
// Original TypeScript signature (returns SequencePlacementPlan).
pub fn createSequencePlacementPlan(_diagram: SequenceDiagram, _options: String /* Pick<SequenceDiagramRenderOptions */, __compact_____minParticipantGap_______: String) {
    // if (diagram.participants.length === 0) {
    //     return {
    //       width: 0,
    //       height: 0,
    //       rows: {
    //         participantHeaderTopY: 0,
    //         participantHeaderY: 0,
    //         participantRuleY: 0,
    //         lifelineStartY: 0,
    //         lifelineEndY: 0,
    //       },
    //       participants: [],
    //       groups: [],
    //       activations: [],
    //       steps: [],
    //     }
    //   }
    //   const indexes = createParticipantIndexMap(diagram)
    //   const compact = options.compact ?? false
    //   let centers = resolveParticipantCenters(
    //     diagram,
    //     indexes,
    //     normalizeSequenceMinParticipantGap(options.minParticipantGap),
    //     compact,
    //   )
    //   const ranges = getGroupRanges(diagram, indexes)
    //   centers = separateExpandedGroupsFromExternalParticipants(diagram, centers, indexes, ranges, compact)
    //   let groups = resolveGroupBounds(diagram, centers, indexes, ranges, compact)
    //   let contentBounds = getDiagramContentBounds(diagram, centers, indexes, compact)
    //   let frameBounds = getFragmentFrameBoundsByStep(centers, diagram.steps, indexes)
    //   const fragmentBounds = (): SequenceHorizontalBounds => {
    //     const result = { leftX: 0, rightX: 0 }
    //     for (const bounds of frameBounds.values()) expandHorizontalBounds(result, bounds.leftX, bounds.rightX)
    //     return result
    //   }
    //   let fragments = fragmentBounds()
    //   const leftOverflow = Math.min(
    //     groups.reduce((left, group) => Math.min(left, group.leftX), 0),
    //     contentBounds.leftX,
    //     fragments.leftX,
    //     0,
    //   )
    //   if (leftOverflow < 0) {
    //     centers = centers.map((center) => center - leftOverflow)
    //     groups = resolveGroupBounds(diagram, centers, indexes, ranges, compact)
    //     contentBounds = getDiagramContentBounds(diagram, centers, indexes, compact)
    //     frameBounds = getFragmentFrameBoundsByStep(centers, diagram.steps, indexes)
    //     fragments = fragmentBounds()
    //   }
    //   const hasGroups = groups.length > 0
    //   const participantLabelHeight = Math.max(
    //     1,
    //     ...diagram.participants.map((participant) => mermaidLabelLines(participant.label).length),
    //   )
    //   const participantHeaderTopY = hasGroups ? 1 : 0
    //   const participantHeaderY = participantHeaderTopY
    //   const participantRuleY = participantHeaderTopY + (compact ? participantLabelHeight - 1 : participantLabelHeight)
    //   const lifelineStartY = participantRuleY + 1
    //   const stepStartY = lifelineStartY + 1
    //   const width = Math.max(contentBounds.rightX + 1, ...groups.map((group) => group.rightX + 1), fragments.rightX + 1)
    // // ... (truncated 155 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const NOTE_HORIZONTAL_PADDING = 2
const GROUP_HORIZONTAL_PADDING = 2
const FRAGMENT_HORIZONTAL_OVERHANG = 3











 note: SequenceNote; textLines: string[]; textX: number; textY: number }
  | {
      type: "fragment"
      fragment: SequenceFragment
      labelText: string
      bounds: SequenceHorizontalBounds
      y: number
      wallsBefore?: SequenceWallPlacement
    }
  | {
      type: "message"
      message: SequenceMessage
      labelLines: string[]
      labelX: number
      labelY: number
      arrowY: number
      fromX: number
      toX: number
      leftX: number
      rightX: number
      headX: number
      direction: 1 | -1
      inlineLabel?: string
    }
  | {
      type: "selfMessage"
      message: SequenceMessage
      labelLines: string[]
      centerX: number
      rightX: number
      topY: number
      bottomY: number
    }



interface SequenceGroupRange {
  group: SequenceParticipantGroup
  startIndex: number
  endIndex: number
}

interface PendingFragmentFrame {
  startIndex: number
  bounds: SequenceHorizontalBounds
}

interface ActiveFragmentFrame {
  bounds: SequenceHorizontalBounds
  boundaryY: number
}

function visualLength(value: string): number {
  return diagramTextWidth(value)
}

function mermaidLabelLines(label: string): string[] {
  const lines = label.split(/(?:<br\s*\/?\s*>|\\n)/i).map((line) => line.trimEnd())
  return lines.length > 0 ? lines : [""]
}

function noteLabelLines(label: string): string[] {
  const lines = mermaidLabelLines(label)
  const width = labelLinesWidth(lines)
  const padding = " ".repeat(NOTE_HORIZONTAL_PADDING)
  return lines.map((line) => `${padding}${line}${" ".repeat(width - visualLength(line))}${padding}`)
}

function messageLabelText(message: SequenceMessage): string {
  return message.number === undefined ? message.label : `${message.number}. ${message.label}`
}

function participantHeaderWidth(label: string, compact: boolean): number {
  const width = labelLinesWidth(mermaidLabelLines(label))
  return compact ? width : Math.max(3, width)
}

function fragmentLabelText(fragment: SequenceFragment): string {
  if (fragment.kind === "end") return ""
  const prefix = fragment.kind === "loop" ? "↻ loop" : fragment.kind
  return ` ${prefix}: ${fragment.label} `
}

function messageLabelLines(label: string): string[] {
  return mermaidLabelLines(label)
}

function labelLinesWidth(lines: string[]): number {
  return lines.reduce((max, line) => Math.max(max, visualLength(line)), 0)
}

function messageWidth(message: SequenceMessage): number {
  return labelLinesWidth(messageLabelLines(messageLabelText(message)))
}

function selfMessageLoopWidthForLines(labelLines: string[]): number {
  return Math.max(10, labelLinesWidth(labelLines) + 4)
}

function selfMessageLoopWidth(message: SequenceMessage): number {
  return selfMessageLoopWidthForLines(messageLabelLines(messageLabelText(message)))
}

function arrowHeadX(toX: number, direction: 1 | -1, head: SequenceMessage["head"]): number {
  return head === undefined ? toX : toX - direction
}

function inlineMessageLabel(
  message: SequenceMessage,
  labelLines: string[],
  fromX: number,
  toX: number,
  compact: boolean,
): string | undefined {
  if (!compact || message.from === message.to || labelLines.length !== 1) return undefined
  const label = ` ${labelLines[0]} `
  return visualLength(label) <= Math.abs(toX - fromX) - 3 ? label : undefined
}

function getStepHeight(
  step: SequenceStep,
  centers: number[],
  participantIndexes: Map<string, number>,
  compact: boolean,
): number {
  if (step.type === "note") return noteLabelLines(step.note.label).length + 2
  if (step.type === "activation") return 0
  if (step.type === "fragment") return 2
  const labelLines = messageLabelLines(messageLabelText(step.message))
  const fromX = centers[participantIndexes.get(step.message.from) ?? -1]
  const toX = centers[participantIndexes.get(step.message.to) ?? -1]
  if (fromX !== undefined && toX !== undefined && inlineMessageLabel(step.message, labelLines, fromX, toX, compact)) {
    return 2
  }
  return labelLines.length + (step.message.from === step.message.to ? 3 : 2)
}

function createParticipantIndexMap(diagram: SequenceDiagram): Map<string, number> {
  return new Map(diagram.participants.map((participant, index) => [participant.id, index]))
}

function getParticipantIndexes(participantIndexes: Map<string, number>, participantIds: string[]): number[] {
  return participantIds.map((id) => participantIndexes.get(id) ?? -1).filter((index) => index >= 0)
}

function groupLabelText(group: SequenceParticipantGroup): string {
  return group.label ? ` ${group.label} ` : ""
}

function getGroupRanges(diagram: SequenceDiagram, participantIndexes: Map<string, number>): SequenceGroupRange[] {
  return diagram.groups.flatMap((group) => {
    const indexes = getParticipantIndexes(participantIndexes, group.participantIds)
    return indexes.length === 0 ? [] : [{ group, startIndex: Math.min(...indexes), endIndex: Math.max(...indexes) }]
  })
}

function getStepParticipantIndexes(step: SequenceStep, participantIndexes: Map<string, number>): number[] {
  if (step.type === "message") {
    return getParticipantIndexes(participantIndexes, [step.message.from, step.message.to])
  }
  if (step.type === "note") return getParticipantIndexes(participantIndexes, step.note.over)
  return []
}

function getStepContentBounds(
  step: SequenceStep,
  centers: number[],
  participantIndexes: Map<string, number>,
): SequenceHorizontalBounds | undefined {
  if (step.type === "message") {
    const fromIndex = participantIndexes.get(step.message.from) ?? -1
    const toIndex = participantIndexes.get(step.message.to) ?? -1
    if (fromIndex < 0 || toIndex < 0) return undefined
    const fromX = centers[fromIndex]!
    const toX = centers[toIndex]!
    if (fromIndex === toIndex) return { leftX: fromX, rightX: fromX + selfMessageLoopWidth(step.message) }
    const leftX = Math.min(fromX, toX)
    const rightX = Mat"#;

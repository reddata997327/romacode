//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/sequence/parser.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { MermaidSyntaxError } from "../diagnostics.js"
//   import type {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns boolean).
pub fn isMermaidSequenceDiagram(_content: String) {
    // return firstMeaningfulMermaidLine(content)?.toLowerCase() === "sequencediagram"
}
// Original TypeScript signature (returns SequenceDiagram).
pub fn parseMermaidSequenceDiagram(_content: String) {
    // const participants: SequenceParticipant[] = []
    //   const messages: SequenceMessage[] = []
    //   const steps: SequenceStep[] = []
    //   const groups: SequenceParticipantGroup[] = []
    //   const blockStack: Array<{ kind: "box" | "alt" | "loop"; lineNumber: number; sourceLine: string }> = []
    //   const groupStack: SequenceParticipantGroup[] = []
    //   let nextMessageNumber: number | undefined
    //   let messageNumberIncrement = 1
    //
    //   for (const source of meaningfulNumberedMermaidLines(content)) {
    //     const line = source.text
    //     if (line.toLowerCase() === "sequencediagram") continue
    //     if (UNSUPPORTED_BIDIRECTIONAL_MESSAGE_RE.test(line)) {
    //       throw new MermaidSyntaxError("sequence", source.lineNumber, line)
    //     }
    //
    //     const autonumberMatch = line.match(AUTONUMBER_RE)
    //     if (autonumberMatch) {
    //       nextMessageNumber = Number.parseInt(autonumberMatch[1] ?? "1", 10)
    //       messageNumberIncrement = Number.parseInt(autonumberMatch[2] ?? "1", 10)
    //       continue
    //     }
    //
    //     const boxMatch = line.match(BOX_RE)
    //     if (boxMatch) {
    //       const group: SequenceParticipantGroup = { label: boxLabelText(boxMatch[1]), participantIds: [] }
    //       groups.push(group)
    //       groupStack.push(group)
    //       blockStack.push({ kind: "box", lineNumber: source.lineNumber, sourceLine: line })
    //       continue
    //     }
    //
    //     const participantMatch = line.match(PARTICIPANT_RE)
    //     if (participantMatch) {
    //       const id = stripQuotes(participantMatch[1]!)
    //       ensureParticipant(participants, id, stripQuotes(participantMatch[2] ?? id), true)
    //       addParticipantToGroup(groupStack[groupStack.length - 1], id)
    //       continue
    //     }
    //
    //     const noteMatch = line.match(NOTE_RE)
    //     if (noteMatch) {
    //       const position = noteMatch[1]!.toLowerCase().replace(/\s+of$/, "") as "over" | "left" | "right"
    //       const over = noteMatch[2]!
    //         .split(",")
    //         .map((participant) => stripQuotes(participant))
    //         .filter((participant) => participant.length > 0)
    //       for (const participant of over) ensureParticipant(participants, participant)
    //       steps.push({
    //         type: "note",
    //         note: {
    //           over,
    //           label: stripQuotes(noteMatch[3]!),
    //           ...(position === "over" ? {} : { position }),
    //         },
    //       })
    //       continue
    //     }
    //
    //     const activationMatch = line.match(ACTIVATION_RE)
    // // ... (truncated 97 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const MESSAGE_RE = /^(.+?)\s*(-->>|->>|--x|-x|--\)|-\)|-->|->)([+-]?)\s*(.+?)\s*:\s*(.*)$/
const NOTE_RE = /^note\s+(over|left\s+of|right\s+of)\s+(.+?)\s*:\s*(.*)$/i
const PARTICIPANT_RE = /^(?:participant|actor)\s+(\S+)(?:\s+as\s+(.+))?$/i
const ACTIVATION_RE = /^(activate|deactivate)\s+(.+)$/i
const BOX_RE = /^box(?:\s+(.+))?$/i
const ALT_RE = /^alt\s+(.+)$/i
const ELSE_RE = /^else(?:\s+(.+))?$/i
const LOOP_RE = /^loop\s+(.+)$/i
const AUTONUMBER_RE = /^autonumber(?:\s+(\d+)(?:\s+(\d+))?)?$/i
const UNSUPPORTED_BIDIRECTIONAL_MESSAGE_RE = /<<-{1,2}>>/
const MESSAGE_OPERATOR_RE = /-->>|->>|--x|-x|--\)|-\)|-->|->/
const CSS_COLOR_NAMES = new Set([
  "black",
  "white",
  "red",
  "green",
  "blue",
  "yellow",
  "cyan",
  "magenta",
  "silver",
  "gray",
  "grey",
  "maroon",
  "olive",
  "lime",
  "aqua",
  "teal",
  "navy",
  "fuchsia",
  "purple",
  "orange",
  "brightblack",
  "brightred",
  "brightgreen",
  "brightblue",
  "brightyellow",
  "brightcyan",
  "brightmagenta",
  "brightwhite",
])

function arrowHeadForSyntax(arrow: string): SequenceArrowHead | undefined {
  if (arrow.endsWith("x")) return "cross"
  if (arrow.endsWith(")")) return "async"
  if (arrow.endsWith(">") && !arrow.endsWith(">>")) return "open"
  return undefined
}

function isBoxColorToken(value: string): boolean {
  const lowerValue = value.toLowerCase()
  return (
    lowerValue === "transparent" ||
    CSS_COLOR_NAMES.has(lowerValue) ||
    /^#[0-9a-f]{3,8}$/i.test(value) ||
    /^rgba?\(.+\)$/i.test(value)
  )
}

function splitLeadingBoxToken(value: string): { token: string; rest: string } {
  if (/^rgba?\(/i.test(value)) {
    const closeIndex = value.indexOf(")")
    if (closeIndex >= 0) {
      return { token: value.slice(0, closeIndex + 1), rest: value.slice(closeIndex + 1).trim() }
    }
  }

  const firstSpace = value.search(/\s/)
  return firstSpace < 0
    ? { token: value, rest: "" }
    : { token: value.slice(0, firstSpace), rest: value.slice(firstSpace + 1).trim() }
}

function boxLabelText(value: string | undefined): string {
  const rawLabel = (value ?? "").trim()
  if ((rawLabel.startsWith('"') && rawLabel.endsWith('"')) || (rawLabel.startsWith("'") && rawLabel.endsWith("'"))) {
    return stripQuotes(rawLabel)
  }

  const label = stripQuotes(rawLabel)
  if (!label) return ""
  const { token, rest } = splitLeadingBoxToken(label)
  return isBoxColorToken(token) ? stripQuotes(rest) : label
}

function addParticipantToGroup(group: SequenceParticipantGroup | undefined, participantId: string): void {
  if (!group || group.participantIds.includes(participantId)) return
  group.participantIds.push(participantId)
}

function ensureParticipant(
  participants: SequenceParticipant[],
  id: string,
  label: string = id,
  replaceExistingLabel: boolean = false,
): void {
  const existing = participants.find((participant) => participant.id === id)
  if (existing) {
    if (replaceExistingLabel) existing.label = label
    return
  }
  participants.push({ id, label })
}"#;

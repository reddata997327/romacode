//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/state/diagram.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import stringWidth from "string-width"
//   import { spatialPathClaim } from "../core/spatial.js"
//   import { expectDiagram } from "../test/diagram.js"
//   import { renderStateDiagram } from "./diagram.js"
//   import { createStateDiagramDrawing, drawStateDiagramGrid } from "./drawing.js"
//   import { createStateDiagramLayout } from "./layout.js"
//   import { parseMermaidStateDiagram } from "./parser.js"
//   import { prepareVisibleStateDiagram } from "./visible-model.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function expectCompleteStateDiagram(source: string, output = renderStateDiagram(source)): void {
  const diagram = prepareVisibleStateDiagram(parseMermaidStateDiagram(source))
  const layout = createStateDiagramLayout(diagram, { minStateGap: 5 })
  const states = diagram.states.filter((state) => state.kind === "state")
  const stateBounds = states.map((state) => layout.bounds.get(state.id)!)

  for (const text of [
    ...states.map((state) => state.label),
    ...diagram.transitions.map((transition) => transition.label),
    ...diagram.notes.flatMap((note) => note.lines),
  ].filter(Boolean)) {
    expect(output).toContain(text)
  }
  for (const [index, bound] of stateBounds.entries()) {
    for (const other of stateBounds.slice(index + 1)) {
      expect(
        bound.left < other.left + other.width &&
          bound.left + bound.width > other.left &&
          bound.top < other.top + other.height &&
          bound.top + bound.height > other.top,
        `${bound.id} overlaps ${other.id}`,
      ).toBe(false)
    }
  }
  const occupiedByNote = layout.noteBounds.map((note) => {
    const connector = spatialPathClaim(`connector:${note.id}`, note.id, "boundary", note.connector!.points)
    return new Set([
      ...Array.from({ length: note.height }, (_, dy) =>
        Array.from({ length: note.width }, (_, dx) => `${note.left + dx}:${note.top + dy}`),
      ).flat(),
      ...connector.spans.flatMap((span) =>
        Array.from({ length: span.toX - span.fromX + 1 }, (_, dx) => `${span.fromX + dx}:${span.y}`),
      ),
    ])
  })
  for (const [index, occupied] of occupiedByNote.entries()) {
    for (const bound of stateBounds) {
      expect(
        Array.from({ length: bound.height }, (_, dy) =>
          Array.from({ length: bound.width }, (_, dx) => occupied.has(`${bound.left + dx}:${bound.top + dy}`)),
        )
          .flat()
          .some(Boolean),
        `${layout.noteBounds[index]!.id} overlaps ${bound.id}`,
      ).toBe(false)
    }
    for (const other of occupiedByNote.slice(index + 1)) {
      expect([...occupied].some((cell) => other.has(cell))).toBe(false)
    }
  }
}

type ResponsiveStateLabelProfile = "short" | "long" | "unicode"

function responsiveStateChain(direction: "LR" | "RL", profile: ResponsiveStateLabelProfile): string {
  const stateLabel = (id: string) => {
    if (profile === "long") return `${id} deliberate state with a long descriptive label`
    if (profile === "unicode") return `${id} 東京<br/>résumé 🚀`
    return `${id} node`
  }
  const transitionLabel = (id: string) => {
    if (profile === "long") return `${id} transition carrying detailed context`
    if (profile === "unicode") return `${id} 東京<br/>✓ prêt`
    return `${id} edge`
  }
  const ids = ["A", "B", "C", "D", "E"]
  return [
    "stateDiagram-v2",
    `direction ${direction}`,
    ...ids.map((id) => `state "${stateLabel(id)}" as ${id}`),
    "[*] --> A",
    ...ids.slice(0, -1).map((id, index) => `${id} --> ${ids[index + 1]}: ${transitionLabel(`E0${index + 1}`)}`),
    "E --> [*]",
  ].join("\n")
}

function renderedStateDimensions(output: string) {
  const lines = output.split("\n")
  return { width: Math.max(...lines.map((line) => stringWidth(line))), height: lines.length }
}

describe("StateDiagram", () => {
  test("detects and parses Mermaid state diagrams", () => {
    const diagram = parseMermaidStateDiagram(`
stateDiagram-v2
  %% request lifecycle
  direction LR
  [*] --> Idle
  Idle --> Loading: submit
  Loading --> Success: done
  Success --> [*]
`)

    expect(diagram.direction).toBe("LR")
    expect(diagram.states).toEqual([
      { id: "__start", label: "●", kind: "start" },
      { id: "Idle", label: "Idle", kind: "state" },
      { id: "Loading", label: "Loading", kind: "state" },
      { id: "Success", label: "Success", kind: "state" },
      { id: "__end", label: "◎", kind: "end" },
    ])
    expect(diagram.transitions).toEqual([
      { from: "__start", to: "Idle", label: "" },
      { from: "Idle", to: "Loading", label: "submit" },
      { from: "Loading", to: "Success", label: "done" },
      { from: "Success", to: "__end", label: "" },
    ])
  })

  test("parses quoted state aliases", () => {
    const diagram = parseMermaidStateDiagram(`
stateDiagram-v2
  state "Waiting<br/>for Payment" as WaitingPayment
  [*] --> WaitingPayment
`)

    expect(diagram.states).toContainEqual({
      id: "WaitingPayment",
      label: "Waiting<br/>for Payment",
      kind: "state",
    })
  })

  test("decodes HTML entities in state, transition, and note labels", () => {
    const diagram = parseMermaidStateDiagram(`stateDiagram-v2
  state "Ready &amp; waiting" as Ready
  Ready --> Done: elapsed &lt;3s
  note right of Done: result &#x2265; 1`)

    expect(diagram.states.find((state) => state.id === "Ready")?.label).toBe("Ready & waiting")
    expect(diagram.transitions[0]?.label).toBe("elapsed <3s")
    expect(diagram.notes[0]?.lines).toEqual(["result ≥ 1"])
  })

  test("parses choice pseudo-states", () => {
    const diagram = parseMermaidStateDiagram(`
stateDiagram-v2
  [*] --> Decision
  state Decision <<choice>>
  Decision --> Accepted: yes
`)

    expect(diagram.states).toContainEqual({ id: "Decision", label: "", kind: "choice" })
  })

  test("parses composite states and notes", () => {
    const diagram = parseMermaidStateDiagram(`
stateDiagram-v2
  state Authenticated {
    [*] --> Idle
    Idle --> Editing: open
  }
  note right of Editing
    Draft changes
  end note
`)

    expect(diagram.composites).toContainEqual({ id: "Authenticated", label: "Authenticated" })
    expect(diagram.states).toContainEqual({
      id: "Idle",
      label: "Idle",
      kind: "state",
      parentId: "Authenticated",
    })
    expect(diagram.states).toContainEqual({
      id: "Authenticated.__start",
      label: "●",
      kind: "start",
      parentId: "Authenticated",
    })
    expect(diagram.notes).toEqual([{ target: "Editing", position: "right", lines: ["Draft changes"] }])
  })

"#;

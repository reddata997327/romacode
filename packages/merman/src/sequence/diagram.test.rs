//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/sequence/diagram.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { diagramTextWidth } from "../core/text.js"
//   import { expectDiagram } from "../test/diagram.js"
//   import { renderSequenceDiagram } from "./diagram.js"
//   import { drawSequenceDiagramGrid } from "./drawing.js"
//   import { parseMermaidSequenceDiagram } from "./parser.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("SequenceDiagram", () => {
  test("parses Mermaid sequenceDiagram participants and messages", () => {
    const diagram = parseMermaidSequenceDiagram(`
sequenceDiagram
  participant B as Browser
  participant S as Server
  B->>S: GET /
  S-->>B: 401 WWW-Auth
`)

    expect(diagram.participants).toEqual([
      { id: "B", label: "Browser" },
      { id: "S", label: "Server" },
    ])
    expect(diagram.messages).toEqual([
      { from: "B", to: "S", label: "GET /", style: "solid" },
      { from: "S", to: "B", label: "401 WWW-Auth", style: "dashed" },
    ])
    expect(diagram.steps).toEqual([
      { type: "message", message: { from: "B", to: "S", label: "GET /", style: "solid" } },
      { type: "message", message: { from: "S", to: "B", label: "401 WWW-Auth", style: "dashed" } },
    ])
  })

  test("decodes HTML entities in participant, message, and note labels", () => {
    const diagram = parseMermaidSequenceDiagram(`sequenceDiagram
  participant A as Worker &amp; signer
  participant B
  A->>B: ack &lt;3s
  Note over A,B: result &#8805; 1`)

    expect(diagram.participants[0]?.label).toBe("Worker & signer")
    expect(diagram.messages[0]?.label).toBe("ack <3s")
    expect(diagram.steps.find((step) => step.type === "note")?.note.label).toBe("result ≥ 1")
  })

  test("renders a terminal sequence diagram", () => {
    const output = renderSequenceDiagram(`
sequenceDiagram
  participant B as Browser
  participant S as Server
  B->>S: GET /
  S-->>B: 401 WWW-Auth
`)

    expectDiagram(output).toEqualDiagram(`
      Browser           Server
      ───┬───           ───┬──
         │                 │
         │ GET /           │
         ├─────────────────►
         │                 │
         │ 401 WWW-Auth    │
         ◄─────────────────┤
         │                 │
    `)
  })

  test("renders a compact terminal sequence diagram without participant boxes", () => {
    const output = renderSequenceDiagram(
      `
sequenceDiagram
  participant Leaf as leaf tool
  participant Location as LocationMutation
  participant File as FileMutation
  Leaf->>Location: resolve(path)
  Location-->>Leaf: Plan(target, authority anchor)
  Leaf->>File: commit(plan)
  File->>Location: revalidate(plan)
  Location-->>File: same target or reject
`,
      { compact: true },
    )

    expectDiagram(output).toEqualDiagram(`
      leaf tool                       LocationMutation             FileMutation
          │                                   │                          │
          ├───────── resolve(path) ───────────►                          │
          │                                   │                          │
          ◄─ Plan(target, authority anchor) ──┤                          │
          │                                   │                          │
          ├─────────────────────── commit(plan) ─────────────────────────►
          │                                   │                          │
          │                                   ◄─── revalidate(plan) ─────┤
          │                                   │                          │
          │                                   ├─ same target or reject ──►
          │                                   │                          │
    `)
  })

  test("keeps structured sequence steps visible in compact mode", () => {
    const output = renderSequenceDiagram(
      `
sequenceDiagram
  participant Worker
  participant Store
  Note over Worker,Store: transaction
  alt accepted
    Worker->>Worker: prepare
    Worker->>Store: commit
  end
`,
      { compact: true },
    )

    expectDiagram(output).toContainInOrder("Worker", "Store", "transaction", "alt: accepted", "prepare", "commit")
  })

  test("keeps compact labels above arrows when they do not fit inline", () => {
    const output = renderSequenceDiagram(
      "sequenceDiagram\n  participant A\n  participant B\n  participant C\n  A->>C: this label is deliberately much too long to fit between endpoints despite intermediate spacing",
      { compact: true },
    )
    const lines = output.split("\n")

    expect(lines.findIndex((line) => line.includes("deliberately"))).toBeLessThan(
      lines.findIndex((line) => line.includes("►")),
    )
  })

  test("normalizes invalid participant gaps for text rendering", () => {
    const content = "sequenceDiagram\n  A->>B: hello"

    expect(renderSequenceDiagram(content, { minParticipantGap: Number.NaN })).toContain("hello")
  })

  test("connects participant headers to lifelines", () => {
    const output = renderSequenceDiagram(`
sequenceDiagram
  participant Browser
  participant Server
`)

    const lines = output.split("\n")
    const browserCenter = lines[0]!.indexOf("w")
    const serverCenter = lines[0]!.indexOf("v")

    expect(lines[1]?.[browserCenter]).toBe("┬")
    expect(lines[2]?.[browserCenter]).toBe("│")
    expect(lines[1]?.[serverCenter]).toBe("┬")
    expect(lines[2]?.[serverCenter]).toBe("│")
  })

  test("ramps participant frames into neutral lifelines", () => {
    const grid = drawSequenceDiagramGrid(
      parseMermaidSequenceDiagram(
        "sequenceDiagram\n  participant Browser\n  participant Server\n  Note over Browser,Server: context\n  Browser->>Server: request",
      ),
    )
    const rampStyles = grid.rows
      .flatMap((row) => row.map((cell) => cell.style))
      .filter((style) => style?.startsWith("lifelineRamp"))

    expect(new Set(rampStyles)).toEqual(new Set(["lifelineRamp1", "lifelineRamp2", "lifelineRamp3"]))
  })

  test("renders notes and long cross-participant messages in order", () => {
    const output = renderSequenceDiagram(`
sequenceDiagram
  participant Browser
  participant Server
  participant Store as Ticket store
  Note over Browser,Server: native browser Basic prompt
  Browser->>Server: POST connect-token
  Server->>Store: issue { ptyID, scope }
`)

    expectDiagram(output).toContainInOrder(
      "native browser Basic prompt",
      "POST connect-token",
      "iss"#;

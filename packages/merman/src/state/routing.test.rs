//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/state/routing.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { diagramTextWidth } from "../core/text.js"
//   import type { StateDiagramBoxBounds } from "./layout.js"
//   import { createStateDiagramLayout } from "./layout.js"
//   import { parseMermaidStateDiagram } from "./parser.js"
//   import {
//   import type { StateVisibleDiagram } from "./visible-model.js"
//   import { prepareVisibleStateDiagram } from "./visible-model.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function bounds(id: string, centerX: number, centerY: number): StateDiagramBoxBounds {
  return { id, left: centerX - 2, top: centerY - 1, width: 5, height: 3, centerX, centerY }
}

describe("createStateTransitionRoutePlans", () => {
  test("classifies horizontal transition behavior before painting", () => {
    const diagram: StateVisibleDiagram = {
      direction: "LR",
      states: ["A", "B", "C"].map((id) => ({ id, label: id, kind: "state" })),
      transitions: [
        { from: "A", to: "B", label: "forward" },
        { from: "B", to: "C", label: "branch" },
        { from: "C", to: "A", label: "reset" },
        { from: "B", to: "B", label: "retry" },
      ],
      composites: [],
      notes: [],
    }
    const placements = new Map([
      ["A", bounds("A", 4, 4)],
      ["B", bounds("B", 14, 4)],
      ["C", bounds("C", 24, 10)],
    ])

    const plans = createStateTransitionRoutePlans(diagram, placements, 18)

    expect(plans.map((plan) => [plan.transition.label, plan.kind])).toEqual([
      ["forward", "horizontal-forward"],
      ["branch", "vertical-elbow"],
      ["reset", "bottom-feedback"],
      ["retry", "self"],
    ])
    expect(plans.find((plan) => plan.kind === "bottom-feedback")).toMatchObject({ railY: 18 })
  })

  test("classifies vertical self-transitions as loops before directional routing", () => {
    const diagram: StateVisibleDiagram = {
      direction: "TB",
      states: [{ id: "Working", label: "Working", kind: "state" }],
      transitions: [{ from: "Working", to: "Working", label: "retry" }],
      composites: [],
      notes: [],
    }

    expect(
      createStateTransitionRoutePlans(diagram, new Map([["Working", bounds("Working", 5, 3)]]), 12)[0],
    ).toMatchObject({
      kind: "self",
    })
  })

  test("allocates separate lanes for parallel transitions", () => {
    const horizontal: StateVisibleDiagram = {
      direction: "LR",
      states: ["A", "B"].map((id) => ({ id, label: id, kind: "state" })),
      transitions: [
        { from: "A", to: "B", label: "first" },
        { from: "A", to: "B", label: "second" },
      ],
      composites: [],
      notes: [],
    }
    const vertical = { ...horizontal, direction: "TB" as const }
    const placements = new Map([
      ["A", bounds("A", 4, 4)],
      ["B", bounds("B", 18, 4)],
    ])
    const verticalPlacements = new Map([
      ["A", bounds("A", 4, 4)],
      ["B", bounds("B", 4, 14)],
    ])

    expect(createStateTransitionRoutePlans(horizontal, placements, 12).map((plan) => plan.kind)).toEqual([
      "horizontal-forward",
      "bottom-parallel",
    ])
    expect(createStateTransitionRoutePlans(vertical, verticalPlacements, 22).map((plan) => plan.kind)).toEqual([
      "vertical",
      "side-parallel",
    ])
  })

  test("uses a bottom lane for same-rank parallel transitions in vertical diagrams", () => {
    const diagram: StateVisibleDiagram = {
      direction: "TB",
      states: ["A", "B"].map((id) => ({ id, label: id, kind: "state" })),
      transitions: [
        { from: "A", to: "B", label: "first" },
        { from: "A", to: "B", label: "second" },
      ],
      composites: [],
      notes: [],
    }
    const placements = new Map([
      ["A", bounds("A", 4, 4)],
      ["B", bounds("B", 18, 4)],
    ])

    expect(createStateTransitionRoutePlans(diagram, placements, 12).map((plan) => plan.kind)).toEqual([
      "horizontal-forward",
      "bottom-parallel",
    ])
  })

  test("routes interleaving independent feedback transitions on opposite sides", () => {
    const diagram: StateVisibleDiagram = {
      direction: "LR",
      states: ["A", "B", "C", "D"].map((id) => ({ id, label: id, kind: "state" })),
      transitions: [
        { from: "A", to: "B", label: "advance" },
        { from: "B", to: "C", label: "continue" },
        { from: "C", to: "D", label: "finish" },
        { from: "C", to: "A", label: "reset A" },
        { from: "D", to: "B", label: "reset B" },
      ],
      composites: [],
      notes: [],
    }
    const placements = new Map([
      ["A", bounds("A", 4, 4)],
      ["B", bounds("B", 14, 4)],
      ["C", bounds("C", 24, 4)],
      ["D", bounds("D", 34, 4)],
    ])
    const plans = createStateTransitionRenderPlans(diagram, placements, 12).filter((plan) =>
      plan.route.transition.label.startsWith("reset"),
    )

    expect(plans.map((plan) => plan.route.kind)).toEqual(["bottom-feedback", "top-feedback"])
    const firstCells = new Set(plans[0]!.path.map(([x, y]) => `${x}:${y}`))
    expect(plans[1]!.path.some(([x, y]) => firstCells.has(`${x}:${y}`))).toBe(false)
  })

  test("routes nested same-side feedback transitions from inner to outer rails", () => {
    const diagram: StateVisibleDiagram = {
      direction: "LR",
      states: ["A", "B", "C", "D"].map((id) => ({ id, label: id, kind: "state" })),
      transitions: [
        { from: "D", to: "A", label: "outer" },
        { from: "C", to: "B", label: "inner" },
      ],
      composites: [],
      notes: [],
    }
    const placements = new Map([
      ["A", bounds("A", 4, 4)],
      ["B", bounds("B", 14, 4)],
      ["C", bounds("C", 24, 4)],
      ["D", bounds("D", 34, 4)],
    ])
    const plans = createStateTransitionRenderPlans(diagram, placements, 12)
    const outer = plans.find((plan) => plan.route.transition.label === "outer")!
    const inner = plans.find((plan) => plan.route.transition.label === "inner")!
    const outerCells = new Set(outer.path.map(([x, y]) => `${x}:${y}`))

    expect(outer.route).toMatchObject({ kind: "bottom-feedback", railY: 15 })
    expect(inner.route).toMatchObject({ kind: "bottom-feedback", railY: 12 })
    expect(inner.path.some(([x, y]) => outerCells.has(`${x}:${y}`))).toBe(false)
  })

  test("allocates duplicate feedback transitions without crossing an independent feedback path", () => {
    const diagram: StateVisibleDiagram = {
      direction: "LR",
      states: ["A", "B", "C", "D"].map((id) => ({ id, label: id, kind: "state" })"#;

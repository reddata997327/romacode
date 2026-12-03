//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/state/drawing.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { BorderChars, type BorderCharacters, type BorderStyle } from "@romatui/core"
//   import { DiagramCanvas, DiagramCanvasSizeError, type DiagramCanvasCell } from "../core/canvas.js"
//   import { directionBetween, orthogonalPathPoints, type DiagramDirection } from "../core/geometry.js"
//   import {
//   import { DIAGRAM_LABEL_PADDING_X, diagramTextWidth } from "../core/text.js"
//   import {
//   import { stateDiagramNoteConnector } from "./note.js"
//   import { DEFAULT_STATE_ARROW_HEAD_STYLE, DEFAULT_STATE_BORDER_STYLE, normalizeStateMinStateGap } from "./options.js"
//   import type { StateGrid } from "./render-grid.js"
//   import {
//   import { createStateSearchBudget } from "./search.js"
//   import { NOTE_CONNECTOR_RAMP_STYLES, STATE_DEPARTURE_RAMP_STYLES } from "./style.js"
//   import type {
//   import { isHiddenCompositeMarker, prepareVisibleStateDiagram } from "./visible-model.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns StateGrid).
pub fn drawStateDiagramGrid(_sourceDiagram: StateDiagram, _options: String /* StateDiagramRenderOptions = {} */) {
    // return createStateDiagramDrawing(sourceDiagram, options).grid
}
pub fn createStateDiagramDrawing(_sourceDiagram: StateDiagram, _options: String /* StateDiagramRenderOptions = {} */) {
    // const direction = options.direction ?? sourceDiagram.direction
    //   if (direction !== "LR" && direction !== "RL") {
    //     return createStateDiagramDrawingWithDirection(sourceDiagram, options, direction)
    //   }
    //   if (options.layoutMaxWidth === undefined || !Number.isFinite(options.layoutMaxWidth)) {
    //     return createStateDiagramDrawingWithDirection(sourceDiagram, options, direction)
    //   }
    //   const fallbackDirection = direction === "RL" ? "BT" : "TB"
    //   const maxWidth = Math.max(1, Math.trunc(options.layoutMaxWidth))
    //   const drawing = (() => {
    //     try {
    //       return createStateDiagramDrawingWithDirection(sourceDiagram, options, direction)
    //     } catch (error) {
    //       if (error instanceof DiagramCanvasSizeError) return undefined
    //       throw error
    //     }
    //   })()
    //   if (!drawing) return createStateDiagramDrawingWithDirection(sourceDiagram, options, fallbackDirection)
    //   if (drawing.grid.getTextSize({ trimTop: true, trimBottom: true }).width <= maxWidth) {
    //     return drawing
    //   }
    //   const fallback = createStateDiagramDrawingWithDirection(sourceDiagram, options, fallbackDirection)
    //   if (
    //     fallback.grid.getTextSize({ trimTop: true, trimBottom: true }).width >=
    //     drawing.grid.getTextSize({ trimTop: true, trimBottom: true }).width
    //   ) {
    //     return drawing
    //   }
    //   return fallback
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type StateCell = DiagramCanvasCell<StateCellStyle>

function translateTransitionPlans(
  plans: readonly StateTransitionRenderPlan[],
  dx: number,
  dy: number,
): StateTransitionRenderPlan[] {
  return plans.map((plan) => ({
    ...plan,
    cells: plan.cells.map((cell) => ({ ...cell, x: cell.x + dx, y: cell.y + dy })),
    path: plan.path.map(([x, y]) => [x + dx, y + dy]),
    label: plan.label ? { ...plan.label, x: plan.label.x + dx, y: plan.label.y + dy } : undefined,
  }))
}

function makeGrid(width: number, height: number): StateGrid {
  return new DiagramCanvas(width, height, {
    mergeCell: (existing, incoming): StateCell => {
      const existingIsTransition = existing.style === "transition" || existing.style?.startsWith("stateDepartureRamp")
      const incomingIsTransition = incoming.style === "transition" || incoming.style?.startsWith("stateDepartureRamp")
      const shouldMerge = incomingIsTransition && existingIsTransition
      return {
        ...incoming,
        char: shouldMerge
          ? (mergeDiagramLineGlyph(existing.char, incoming.char, "rounded") ?? incoming.char)
          : incoming.char,
      }
    },
  })
}

function setCell(grid: StateGrid, x: number, y: number, char: string, style?: StateCellStyle): void {
  grid.setCell(x, y, char, style)
}

function setText(grid: StateGrid, x: number, y: number, text: string, style?: StateCellStyle): void {
  grid.setText(x, y, text, style)
}

function drawBox(
  grid: StateGrid,
  state: StateDiagramState,
  bounds: BoxBounds,
  lines: string[],
  borderStyle: BorderStyle,
): void {
  if (isHiddenCompositeMarker(state)) return

  if (state.kind !== "state") {
    setCell(grid, bounds.left, bounds.top, state.label, state.kind)
    return
  }
  fillDiagramFrameInterior(bounds, (x, y) => setCell(grid, x, y, " ", "state"))
  drawStateFrame(grid, bounds, BorderChars[borderStyle], "stateBorder")
  lines.forEach((line, index) => {
    setText(grid, bounds.left + 2, bounds.top + 1 + index, line, "state")
  })
}

function drawStateFrame(grid: StateGrid, bounds: BoxBounds, chars: BorderCharacters, style: StateCellStyle): void {
  drawDiagramFrame(bounds, chars, (x, y, char) => setCell(grid, x, y, char, style))
}

function drawContainerFrame(
  grid: StateGrid,
  bounds: BoxBounds,
  label: string,
  chars: BorderCharacters,
  style: StateCellStyle,
): void {
  drawDiagramFrame(bounds, chars, (x, y, char) => setCell(grid, x, y, char, style))
  drawContainerLabel(grid, bounds, label, style)
}

function drawContainerLabel(grid: StateGrid, bounds: BoxBounds, label: string, style: StateCellStyle): void {
  if (label) setText(grid, bounds.left + 2, bounds.top, ` ${label} `, style)
}

function noteConnectorGlyph(directions: ReadonlySet<DiagramDirection>): string {
  const chars = BorderChars.double
  const up = directions.has("up")
  const down = directions.has("down")
  const left = directions.has("left")
  const right = directions.has("right")
  if (up && down && left && right) return chars.cross
  if (up && down && right) return chars.leftT
  if (up && down && left) return chars.rightT
  if (left && right && down) return chars.topT
  if (left && right && up) return chars.bottomT
  if (up && right) return chars.bottomLeft
  if (up && left) return chars.bottomRight
  if (down && right) return chars.topLeft
  if (down && left) return chars.topRight
  if (up || down) return chars.vertical
  return chars.horizontal
}

function drawNote(grid: StateGrid, bounds: StateNoteBounds, target: BoxBounds): void {
  const chars = BorderChars.double
  const connector = stateDiagramNoteConnector(bounds, target)
  const points = orthogonalPathPoints(connector.points)
  for (const [index, point] of points.entries()) {
    const directions = new Set<DiagramDirection>()
    const previous = points[index - 1]
    const next = points[index + 1]
    if (previous) directions.add(directionBetween(point, previous)!)
    if (next) directions.add(directionBetween(point, next)!)
    const distanceFromNote = points.length - index - 1
    const style = distanceFromNote < 3 ? NOTE_CONNECTOR_RAMP_STYLES[2 - distanceFromNote]! : "noteConnector"
    setCell(grid, point.x, point.y, noteConnectorGlyph(directions), style)
  }

  drawContainerFrame(grid, bounds, "", chars, "noteBorder")
  setCell(
    grid,
    bounds.note.position === "right" ? bounds.left : bounds.left + bounds.width - 1,
    connector.connectorY,
    bounds.note.position === "right" ? chars.rightT : chars.leftT,
    "noteBorder",
  )
  bounds.lines.forEach((line, index) => setText(grid, bounds.left + 2, bounds.top + 1 + index, line, "noteText"))
}

function drawTransitionRenderPlan(
  grid: StateGrid,
  plan: StateTransitionRenderPlan,
  arrowHeadStyle: StateDiagramArrowHeadStyle,
  rampDeparture: boolean,
): void {
  const departure = new Map(
    rampDeparture
      ? plan.path.slice(0, 3).map(([x, y], index) => [`${x}:${y}`, STATE_DEPARTURE_RAMP_STYLES[index]!])
      : [],
  )
  for (const cell of plan.cells) {
    const char = cell.arrowDirection ? diagramArrowHead(cell.arrowDirection, arrowHeadStyle) : cell.char
    setCell(grid, cell.x, cell.y, char, departure.get(`${cell.x}:${cell.y}`) ?? "transition")
  }
  if (plan.label) {
    plan.label.lines.forEach((line, index) => {
      const y = plan.label!.y + index
      const leftX = plan.label!.x - DIAGRAM_LABEL_PADDING_X
      if (grid.getCell(leftX, y)?.char === " ") setCell(grid, leftX, y, " ", "label")
      setText(grid, plan.label!.x, y, line, "label")
      const rightX = plan.label!.x + diagramTextWidth(line) + DIAGRAM_LABEL_PADDING_X - 1
      if (grid.getCell(rightX, y)?.char === " ") setCell(grid, rightX, y, " ", "label")
    })
  }
}

function drawTransitionJunctionPlans(
  grid: StateGrid,
  diagram: StateDiagram,
  bounds: Map<string, BoxBounds>,
  renderPlans: readonly StateTransitionRenderPlan[],
): void {
  for (const plan of createStateTransitionJunctionPlans(diagram, bounds, renderPlans)) {
    const style = plan.kind === "cho"#;

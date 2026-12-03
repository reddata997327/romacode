//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/font/cover-title.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { onCleanup, onMount } from "solid-js"
//   import { buildOrder, cells, contours, type Letter } from "~/lib/font-content"
//   import { prefersReducedMotion } from "./plate"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn CoverTitle() {
    // let root!: HTMLSpanElement
    //   let canvas!: HTMLCanvasElement
    //
    //   onMount(() => {
    //     const context = canvas.getContext("2d")!
    //     const reduced = prefersReducedMotion()
    //     let md = 16
    //     let dpr = 1
    //     let palette: Palette = { ink: "#141414", blue: "#3b5cf6", faint: "#bbb" }
    //     let elapsed = reduced ? END : 0
    //     let last: number | undefined
    //     let played = false
    //     let frame = 0
    //
    //     const layout = () => {
    //       dpr = Math.max(1, Math.round(window.devicePixelRatio || 1))
    //       const width = root.clientWidth
    //       // Whole device pixels per module.
    //       md = Math.max(4, Math.floor((width * dpr) / WIDTH))
    //       canvas.width = md * WIDTH
    //       canvas.height = Math.round(md * HEIGHT)
    //       canvas.style.width = `${canvas.width / dpr}px`
    //       canvas.style.height = `${canvas.height / dpr}px`
    //       const style = getComputedStyle(canvas)
    //       palette = { ink: style.color, blue: style.borderTopColor, faint: style.outlineColor }
    //     }
    //
    //     // Module units to device pixels.
    //     const X = (x: number) => Math.round((LEFT + x) * md)
    //     const Y = (y: number) => Math.round((TOP + y) * md)
    //
    //     /** An axis-aligned hairline from a to b, `progress` of the way, one device pixel thick. * /
    //     const hairline = (a: [number, number], b: [number, number], progress = 1, dashed = false) => {
    //       const x0 = X(a[0])
    //       const y0 = Y(a[1])
    //       const x1 = X(a[0] + (b[0] - a[0]) * progress)
    //       const y1 = Y(a[1] + (b[1] - a[1]) * progress)
    //       // A right or bottom edge sits on the last pixel inside its cell, so lines never double up.
    //       const x = Math.min(x0, x1) - (x0 === x1 && x0 === canvas.width ? 1 : 0)
    //       const y = Math.min(y0, y1)
    //       const w = Math.max(1, Math.abs(x1 - x0))
    //       const h = Math.max(1, Math.abs(y1 - y0))
    //       if (!dashed) return context.fillRect(x, y, w, h)
    //       // Dashes of 3 on, 3 off, along the dominant axis
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const WORD = "romacode"
const COLS = WORD.length * 5 - 1
// Canvas margins, in modules: room for registration marks, dimension ticks and the counter.
const LEFT = 1
const TOP = 1.5
const BOTTOM = 2.6
const WIDTH = COLS + LEFT * 2
const HEIGHT = 7 + TOP + BOTTOM

// Phase budgets in milliseconds; each phase's moves share its budget in proportion to length.
const PHASES = { metrics: 420, grids: 620, outlines: 820, fill: 760, shade: 380 }
// After the last move the plot settles: the pen, readout and counter fade out and the guides dim.
const SETTLE = 360
// The shade: the ink at the page's paper shade opacity.
const SHADE_ALPHA = 0.22

/** A move of the pen in module units: drawing (pen down) or travelling (pen up). */
type Move = {
  kind: "metric" | "grid" | "outline" | "travel" | "fill" | "shade"
  from: [number, number]
  to: [number, number]
  start: number
  duration: number
  letter: number
  // Which phase the move belongs to, in order.
  phase: number
  // For a shade move: the shade cell it fills.
  cell?: [number, number]
}

const units = (value: number) => Math.round(value * 120)
const length = (move: Pick<Move, "from" | "to">) =>
  Math.abs(move.to[0] - move.from[0]) + Math.abs(move.to[1] - move.from[1])

/**
 * The plot, as a list of moves with start times. Sequence: rule the four metric lines across the
 * word, draw each glyph's 4 × 7 grid, trace each outline along its contours, fill each letter
 * module by module, then lay in each shade module. Pen-up travel moves join the drawing moves.
 */
const program = (() => {
  const phases: { name: keyof typeof PHASES; moves: Omit<Move, "start" | "duration" | "phase">[] }[] = []
  // Metric lines: ascender (row 0), x-height (row 1), baseline (row 6), descender (row 7), alternating direction.
  phases.push({
    name: "metrics",
    moves: [0, 1, 6, 7].map((row, index) => ({
      kind: "metric" as const,
      from: [index % 2 ? COLS : 0, row] as [number, number],
      to: [index % 2 ? 0 : COLS, row] as [number, number],
      letter: -1,
    })),
  })
  // One continuous module grid across the word, built letter by letter: each letter's five
  // verticals, then eight horizontals that also run on across the one-module gap to the next
  // letter, so the gaps are squares too. Serpentine, like a plotter that never lifts.
  phases.push({
    name: "grids",
    moves: [...WORD].flatMap((_, letter) => {
      const x = letter * 5
      const right = Math.min(x + 5, COLS)
      return [
        ...[0, 1, 2, 3, 4].map((col) => ({
          kind: "grid" as const,
          from: [x + col, col % 2 ? 7 : 0] as [number, number],
          to: [x + col, col % 2 ? 0 : 7] as [number, number],
          letter,
        })),
        ...[0, 1, 2, 3, 4, 5, 6, 7].map((row) => ({
          kind: "grid" as const,
          from: [row % 2 ? right : x, row] as [number, number],
          to: [row % 2 ? x : right, row] as [number, number],
          letter,
        })),
      ]
    }),
  })
  // Outlines: every contour, vertex to vertex, in the glyph's own order.
  phases.push({
    name: "outlines",
    moves: [...WORD].flatMap((char, letter) =>
      contours(char as Letter).flatMap((points) =>
        points.map((point, index) => {
          const next = points[(index + 1) % points.length]
          return {
            kind: "outline" as const,
            from: [letter * 5 + point[0] / 6, point[1] / 6] as [number, number],
            to: [letter * 5 + next[0] / 6, next[1] / 6] as [number, number],
            letter,
          }
        }),
      ),
    ),
  })
  // Fill: one move per letter; its modules appear whole, one per step, in build order.
  phases.push({
    name: "fill",
    moves: [...WORD].map((_, letter) => ({
      kind: "fill" as const,
      from: [letter * 5, 0] as [number, number],
      to: [letter * 5 + 4, 7] as [number, number],
      letter,
    })),
  })
  // Shade: one move per shade module, in reading order.
  phases.push({
    name: "shade",
    moves: [...WORD].flatMap((char, letter) =>
      cells(char as Letter, "+").map(([col, row]) => ({
        kind: "shade" as const,
        from: [letter * 5 + col, row] as [number, number],
        to: [letter * 5 + col + 1, row + 1] as [number, number],
        letter,
        cell: [letter * 5 + col, row] as [number, number],
      })),
    ),
  })

  const moves: Move[] = []
  let clock = 0
  let pen: [number, number] = [0, 0]
  for (const [index, phase] of phases.entries()) {
    // Insert travel moves, then share the phase's time in proportion to each move's weight.
    const sequence: Omit<Move, "start" | "duration" | "phase">[] = []
    for (const move of phase.moves) {
      if (pen[0] !== move.from[0] || pen[1] !== move.from[1])
        sequence.push({ kind: "travel", from: pen, to: move.from, letter: move.letter })
      sequence.push(move)
      pen = move.to
    }
    // Travel is quick; fills and shades weigh like their area.
    const weight = (move: Omit<Move, "start" | "duration" | "phase">) =>
      move.kind === "travel"
        ? length(move) * 0.25
        : move.kind === "fill"
          ? 14
          : move.kind === "shade"
            ? 1
            : length(move)
    const total = sequence.reduce((sum, move) => sum + weight(move), 0)
    for (const move of sequence) {
      const duration = (weight(move) / total) * PHASES[phase.name]
      moves.push({ ...move, start: clock, duration, phase: index })
      clock += duration
    }
  }
  return { moves, end: clock }
})()

const END = program.end + SETTLE

type Palette = { ink: string; blue: string; faint: string }

/**
 * The cover title, plotted. A pen rules this font's metric lines across the word, draws each
 * glyph's 4 × 7 grid, traces every outline vertex to vertex, then fills the letters and their shade
 * module by module (each module whole on its step), with pen-up travel shown dashed, a coordinate
 * readout at the pen, a running counter, registration marks and module ticks. Every line is a
 * one"#;

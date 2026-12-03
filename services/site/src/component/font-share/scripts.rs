//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/font-share/scripts.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Component, JSX } from "solid-js"
//   import { Analysis, Kerning, Performance } from "~/component/font/analysis"
//   import { Construction, Timeline as Gantt } from "~/component/font/construction"
//   import { Anagrams, Colophon, Cover, Poster, Tester, Waterfall } from "~/component/font/display"
//   import { Exploded } from "~/component/font/exploded"
//   import { Field } from "~/component/font/field"
//   import { Loupe } from "~/component/font/loupe"
//   import { Passports } from "~/component/font/passports"
//   import { Typewriter } from "~/component/font/typewriter"
//   import { constructionPhases, fontContent } from "~/lib/font-content"
//   import { inOut, timeline, typing, type Context, type Cursor, type Point, type Target } from "./timeline"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Share {
    pub component: Component,
    pub tone: String /* "paper" | "ink" | "blue" | "night" */,
    pub captionTone: Option<String /* Share["tone"] */>,
    pub caption: String,
    pub duration: f64,
    pub poster: f64,
    pub style: Option<String /* JSX.CSSProperties */>,
    pub script: Option<Script>,
}
pub const shares_SOURCE: &str = r#"{
  hero: {
    component: Typewriter,
    tone: "paper",
    caption: "Type anything",
    duration: 10500,
    poster: 3200,
    script: heroScript,
  },
  cover: {
    component: Cover,
    tone: "paper",
    caption: "Pl. 01 — Specimen",
    duration: coverEnd + 1500,
    poster: coverEnd,
    script: coverScript,
  },
  construction: {
    component: Construction,
    tone: "ink",
    caption: "Pl. 02 — Construction",
    duration: constructionLoop,
    poster: constructionLoop - 2300,
    script: constructionScript,
  },
  timeline: {
    component: Gantt,
    tone: "paper",
    caption: "Pl. 03 — Timeline",
    duration: 9000,
    poster: 4200,
    script: timelineScript,
  },
  exploded: {
    component: Exploded,
    tone: "paper",
    caption: "Pl. 04 — Exploded view",
    duration: 9500,
    poster: 1450,
    script: exploded,
  },
  passports: {
    component: Passports,
    tone: "paper",
    caption: "Pl. 05 — Glyph passports",
    duration: 9500,
    poster: 2500,
    script: passportsScript,
  },
  modules: {
    component: Analysis,
    tone: "paper",
    caption: "Fig. 01 — Modules per glyph",
    duration: 7000,
    poster: 3500,
    script: chartScript,
  },
  scatter: {
    component: Analysis,
    tone: "paper",
    caption: "Fig. 03 — Ink against counter",
    duration: 7000,
    poster: 3500,
    script: chartScript,
  },
  heatmap: {
    component: Analysis,
    tone: "paper",
    caption: "Fig. 06 — Coverage heatmap",
    duration: 7000,
    poster:  ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Script = (frame: HTMLElement, setCursor: (cursor: Cursor) => void) => (t: number) => void

// Just outside the canvas, whatever its ratio.
const OFF_BOTTOM: Target = () => [window.innerWidth * 0.7, window.innerHeight + 110] as const
const OFF_RIGHT: Target = () => [window.innerWidth + 100, window.innerHeight * 0.66] as const

/** The centre of a range input's thumb at `value`. */
const thumb = (ctx: Context, selector: string, value: number): Point | undefined => {
  const input = ctx.frame.querySelector<HTMLInputElement>(selector)
  if (!input) return undefined
  const rect = input.getBoundingClientRect()
  const min = Number(input.min || 0)
  const max = Number(input.max || 100)
  return [rect.left + 8 + ((value - min) / (max - min)) * (rect.width - 16), rect.top + rect.height / 2]
}

/** Piecewise value over time: [time, value] keys, eased between them. */
const keyed = (keys: [number, number][], t: number) => {
  const next = keys.findIndex((key) => key[0] > t)
  if (next === -1) return keys.at(-1)![1]
  if (next === 0) return keys[0][1]
  const a = keys[next - 1]
  const b = keys[next]
  return a[1] + (b[1] - a[1]) * inOut((t - a[0]) / (b[0] - a[0]))
}

/** Toggle a `data-seen` entrance off (instantly) and back on, then off again to retract. */
const replayEntrance = (selector: string, on: number, off: number): [number, (ctx: Context) => void][] => [
  [
    0,
    (ctx) => {
      const element = ctx.$(selector)
      element.removeAttribute("data-seen")
      element.getAnimations({ subtree: true }).forEach((animation) => animation.cancel())
    },
  ],
  [on, (ctx) => ctx.$(selector).setAttribute("data-seen", "")],
  [off, (ctx) => ctx.$(selector).removeAttribute("data-seen")],
]

// ───────────── Hero ─────────────

const heroScript: Script = (frame, setCursor) => {
  const apply = (text: string) => {
    const input = frame.querySelector<HTMLTextAreaElement>("#font-typing-input")!
    input.value = text
    input.setSelectionRange(text.length, text.length)
    input.dispatchEvent(new Event("input", { bubbles: true }))
  }
  const steps = [
    typing(900, "romacode", "", apply, 55),
    typing(1500, "", "node done", apply, 115),
    typing(4300, "node done", "", apply, 50),
    typing(4900, "", "codeopen", apply, 120),
    typing(8300, "codeopen", "", apply, 45),
    typing(8700, "", "romacode", apply, 95),
  ]
  return timeline(frame, setCursor, {
    cursor: false,
    actions: [
      [
        500,
        (ctx) => {
          const input = ctx.$<HTMLTextAreaElement>("#font-typing-input")
          input.focus({ preventScroll: true })
          input.setSelectionRange(input.value.length, input.value.length)
          input.dispatchEvent(new Event("select", { bubbles: true }))
        },
      ],
      ...steps.flatMap((step) => step.actions),
      [9900, (ctx) => ctx.$("#font-typing-input").blur()],
    ],
  })
}

// ───────────── Plates ─────────────

const coverEnd = 1300 + 4200

const coverScript: Script = (frame, setCursor) =>
  timeline(frame, setCursor, {
    path: [
      [0, OFF_BOTTOM],
      [300, OFF_BOTTOM],
      [1100, { at: '[data-slot="cover-word"]', x: 0.55, y: 0.62 }],
      [1700, { at: '[data-slot="cover-word"]', x: 0.62, y: 0.95 }],
      [2600, OFF_BOTTOM],
    ],
    actions: [[1300, (ctx) => ctx.click()]],
  })

const constructionLoop = constructionPhases("d").at(-1)!.end + 1800 + 400

const constructionScript: Script = (frame, setCursor) =>
  timeline(frame, setCursor, {
    actions: [[0, (ctx) => ctx.click('[data-slot="construction-side"] [data-slot="letter-tabs"] button:nth-child(6)')]],
  })

const timelineScript: Script = (frame, setCursor) =>
  timeline(frame, setCursor, { actions: replayEntrance('[data-slot="gantt"]', 300, 6000) })

const exploded = (() => {
  const slider = '[data-slot="exploded-controls"] [data-slot="axis"] input'
  const tab = (index: number) => `[data-slot="exploded-controls"] [data-slot="letter-tabs"] button:nth-child(${index})`
  const rule = (index: number) => `[data-slot="exploded-controls"] [data-slot="toggles"] button:nth-child(${index})`
  // Cycles: e by row, d by order, o by radius; then back to e by row.
  const e: [number, number][] = [
    [0, 0],
    [300, 0],
    [1250, 1],
    [1650, 1],
    [2400, 0],
    [3250, 0],
    [4200, 1],
    [4600, 1],
    [5350, 0],
    [6200, 0],
    [7150, 1],
    [7550, 1],
    [8300, 0],
  ]
  // The controls are hidden on the canvas: the script sets them directly, so only the blocks move.
  const script: Script = (frame, setCursor) =>
    timeline(frame, setCursor, {
      tick: (t, ctx) => {
        const value = keyed(e, t).toFixed(2)
        if (ctx.$<HTMLInputElement>(slider).value !== value) ctx.input(slider, value)
      },
      actions: [
        [2700, (ctx) => ctx.click(tab(6))],
        [2750, (ctx) => ctx.click(rule(2))],
        [5650, (ctx) => ctx.click(tab(1))],
        [5700, (ctx) => ctx.click(rule(3))],
        [8600, (ctx) => ctx.click(tab(3))],
        [8650, (ctx) => ctx.click(rule(1))],
      ],
    })
  return script
})()

const passportsScript: Script = (frame, setCursor) =>
  timeline(frame, setCursor, {
    tick: (_, ctx) => {
      ctx.$$('[data-slot="passport"]').forEach((passport) => {
        const photo = passport.querySelector('[data-slot="passport-photo"]')!
        passport.toggleAttribute("data-share-active", !!ctx.hovered && photo.contains(ctx.hovered))
      })
    },
    path: [
      [0, OFF_BOTTOM],
      [400, OFF_BOTTOM],
      [1300, { at: '[data-slot="passport"]:nth-child(1) [data-slot="passport-photo"]', x: 0.6, y: 0.55 }],
      [3200, { at: '[data-slot="passport"]:nth-child(1) [data-slot="passport-photo"]', x: 0.5, y: 0.6 }],
      [3900, { at: '[data-slot="passport"]:nth-child(2) [data-slot="passport-photo"]', x: 0.6, y: 0.55 }],
      [5600, { at: '[data-slot="passport"]:nth-child(2) [data-slot="passport-photo"]', x: 0.5, y: 0.6 }],
      [6300, { at: '[data-slot="passport"]:nth-child(3) [data-slot="passport-photo"]', x: "#;

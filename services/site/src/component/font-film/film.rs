//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/font-film/film.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import "./film.css"
//   import { createMemo, For, Index, Show, type JSX } from "solid-js"
//   import { GlyphShape, layout, type GlyphMode } from "~/component/font/glyph"
//   import { clamp, ease, span } from "~/component/font/plate"
//   import {
//   import { explodeFactor } from "./motion"
//   import { cue, fps, shots, shotAt, type CueID } from "./timeline"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum FilmFormat {
    Wide,
    Tall,
}
impl FilmFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            FilmFormat::Wide => "wide",
            FilmFormat::Tall => "tall",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum BoxStyle {
    Registration,
    Brackets,
    Modules,
}
impl BoxStyle {
    pub fn as_str(&self) -> &'static str {
        match self {
            BoxStyle::Registration => "registration",
            BoxStyle::Brackets => "brackets",
            BoxStyle::Modules => "modules",
        }
    }
}
pub fn Film(_props______time________number___format___FilmFormat___box___BoxStyle___poster____inverted_____light___: String) {
    // const tall = props.format === "tall"
    //   const outer = tall ? 1080 : 1920
    //   const W = outer - SIDE * 2
    //   const full = tall ? 1350 : 1080
    //   const H = full - BAR * 2
    //   const shot = createMemo(() => shotAt(props.time()))
    //   const index = () => shots.indexOf(shot()) + 1
    //   const ending = () => clamp((props.time() - cue("yours").beats[2]) / 0.8)
    //
    //   return (
    //     <div
    //       data-component="font-film"
    //       data-format={tall ? "tall" : "wide"}
    //       style={{ width: `${outer}px`, height: `${full}px` }}
    //     >
    //       <div data-slot="film-bar">
    //         <span>Romacode Font — The film</span>
    //         <span>
    //           {props.poster
    //             ? "Pl. 00 · The film"
    //             : `Sc. ${String(index()).padStart(2, "0")}/${shots.length} · ${shot().label}`}
    //         </span>
    //       </div>
    //       <svg
    //         data-slot="film-frame"
    //         viewBox={`0 0 ${W} ${H}`}
    //         width={W}
    //         height={H}
    //         style={{ margin: `0 ${SIDE}px` }}
    //         shape-rendering="crispEdges"
    //       >
    //         <Show when={!props.poster && shot()} keyed>
    //           {(item) => <Scene shot={item} c={context(item)} />}
    //         </Show>
    //         <Show when={props.poster}>{(tone) => <PosterScene tone={tone()} c={context(shots[0])} />}</Show>
    //       </svg>
    //       <div data-slot="film-bar">
    //         <span>TC {timecode(props.time())}</span>
    //         <span>github.com/reddata997327/romacode/font</span>
    //       </div>
    //       {/* The ending: the whole frame, bars included, fades to black under "yours alone" and stays black. * /}
    //       <Show when={!props.poster && ending() > 0}>
    //         <div data-slot="film-fade" style={{ opacity: ending() }} />
    //       </Show>
    //     </div>
    //   )
    //
    //   function context(item: Shot): Ctx {
    //     return {
    //       t: () => props.time() - item.start,
    //       length: item.end - item.start,
    //       W,
    //       H,
    //       tall,
    //       at: (id, beat = 0) => cue(id).beats[beat] - item.start,
    //       box: props.box ?? "registration",
    //     }
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** How the compromise shot marks a letter the font does not draw. */
type Shot = (typeof shots)[number]
type Ctx = {
  /** Seconds since the shot's first frame. */
  t: () => number
  /** The shot's length in seconds, for camera moves that span it. */
  length: number
  W: number
  H: number
  tall: boolean
  /** A narration beat, in seconds from the shot's first frame. */
  at: (cue: CueID, beat?: number) => number
  box: BoxStyle
}

const BAR = 60
/** The picture sits inside the letterbox with this margin left and right; the bar labels align with
 * its edges, and copy inside the picture keeps INSET from them. */
const SIDE = 40
const INSET = 40
const tones = {
  dark: {
    "--bg": "#0c0c0c",
    "--ink": "#f2f2f2",
    "--glyph-ink": "#f2f2f2",
    "--shade": "#484848",
    "--glyph-shadow": "#484848",
    "--accent": "#4f8bff",
    "--line": "rgb(242 242 242 / 0.16)",
    "--muted": "rgb(242 242 242 / 0.5)",
  },
  light: {
    "--bg": "#fbfbfb",
    "--ink": "#141414",
    "--glyph-ink": "#141414",
    "--shade": "#cecece",
    "--glyph-shadow": "#cecece",
    "--accent": "#3b5cf6",
    "--line": "rgb(20 20 20 / 0.14)",
    "--muted": "rgb(20 20 20 / 0.5)",
  },
  blue: {
    "--bg": "#3b5cf6",
    "--ink": "#ffffff",
    "--glyph-ink": "#ffffff",
    "--shade": "#8095f9",
    "--glyph-shadow": "#8095f9",
    "--accent": "#0c0c0c",
    "--line": "rgb(255 255 255 / 0.28)",
    "--muted": "rgb(255 255 255 / 0.7)",
  },
} satisfies Record<string, JSX.CSSProperties>
type Tone = keyof typeof tones

/**
 * "Romacode. Six letters.": the whole film as a pure function of `time`, in seconds. Every frame is
 * SVG built from the font's own outlines and module maps, so a recorder can step it frame by frame.
 * Wide is 1920 × 1080 letterboxed to 2:1; tall is 1080 × 1350 for social.
 */


function Scene(props: { shot: Shot; c: Ctx }) {
  const scenes = {
    module: ModuleScene,
    grid: GridScene,
    alphabet: AlphabetScene,
    letters: LettersScene,
    parade: ParadeScene,
    compromise: CompromiseScene,
    curves: CurvesScene,
    plotter: PlotterScene,
    measure: MeasureScene,
    loupe: LoupeScene,
    kerning: KerningScene,
    exploded: ExplodedScene,
    bytes: BytesScene,
    thousands: ThousandsScene,
    terminal: TerminalScene,
    variants: VariantsScene,
    yours: YoursScene,
  }
  const Component = scenes[props.shot.id]
  return <Component c={props.c} />
}

/* ───────────────────────── Shared pieces ───────────────────────── */

function Stage(props: { tone: Tone; c: Ctx; children: JSX.Element; push?: [number, number]; at?: [number, number] }) {
  const transform = () => {
    if (!props.push) return undefined
    const [from, to] = props.push
    const [cx, cy] = props.at ?? [props.c.W / 2, props.c.H / 2]
    const scale = from + (to - from) * ease.inOut(props.c.t() / props.c.length)
    return `translate(${cx} ${cy}) scale(${scale}) translate(${-cx} ${-cy})`
  }
  return (
    <g style={tones[props.tone]}>
      <rect width={props.c.W} height={props.c.H} fill="var(--bg)" />
      <g transform={transform()}>{props.children}</g>
    </g>
  )
}

function Glyph(props: { letter: Letter; x: number; y: number; m: number; mode?: GlyphMode; opacity?: number }) {
  return (
    <g transform={`translate(${props.x} ${props.y}) scale(${props.m / 6})`} opacity={props.opacity}>
      <GlyphShape letter={props.letter} mode={props.mode} />
    </g>
  )
}

function Mono(props: {
  x: number
  y: number
  size?: number
  anchor?: "start" | "middle" | "end"
  fill?: string
  opacity?: number
  children: JSX.Element
}) {
  return (
    <text
      data-type="mono"
      x={props.x}
      y={props.y}
      font-size={String(props.size ?? 18)}
      text-anchor={props.anchor ?? "start"}
      fill={props.fill ?? "var(--muted)"}
      opacity={props.opacity}
    >
      {props.children}
    </text>
  )
}

/** The wordmark's rows for this format: one line wide, two lines tall. */
function wordRows(text: string, c: Ctx, split: number) {
  return c.tall ? [text.slice(0, split), text.slice(split)] : [text]
}

/** Lays out rows of text in cell units at module size `m`, centred in the frame. */
function placeRows(rows: string[], c: Ctx, fill = 0.86, maxM = 999) {
  const cols = Math.max(...rows.map((row) => layout(row).width / 6))
  const tall = rows.length * 7 + (rows.length - 1) * 2
  const m = Math.min(maxM, Math.floor(Math.min((c.W * fill) / cols, (c.H * 0.8) / tall)))
  const oy = Math.round((c.H - tall * m) / 2)
  return {
    m,
    items: rows.flatMap((row, r) => {
      const shape = layout(row)
      const ox = Math.round((c.W - (shape.width / 6) * m) / 2)
      return shape.items.map((item) => ({
        ...item,
        px: ox + (item.x / 6) * m,
        py: oy + r * 9 * m,
      }))
    }),
    ox: Math.round((c.W - cols * m) / 2),
    oy,
    cols,
    rows: tall,
  }
}

const fmt = (value: number) => Math.round(value).toLocaleString("en-US")
const pad = (value: number, length = 2) => String(value).padStart(length, "0")

function timecode(time: number) {
  const frame = Math.round(time * fps)
  return `${pad(Math.floor(frame / (fps * 3600)))}:${pad(Math.floor(frame / (fps * 60)) % 60)}:${pad(Math.floor(frame / fps) % 60)}:${pad(frame % fps)}`
}

/** A stable pseudo-random number in [0, 1) for an integer seed. */
function hash(seed: number) {
  const value = Math.sin(seed * 12.9898 + 78.233) * 43758.5453
  return value - Math.floor(value)
}

/* ───────────────────────── 01 One module ───────────────────────── */

function ModuleScene(props: { c: Ctx }) {
  const c = props.c
  const S = Math.round((Math.min(c.W, c.H) * 0.34) / 12) * 12
  const x0 = Math.round(c.W / 2 - S / 2)
  const y0 = Math.round(c.H / 2 - S / 2)
  const draw = () => span(c.t(), c.at("square") - 0.15, 1.1)
  const filled = () => c.t() > c.at("square") + 1.25
  const dims = () => ease.outExpo(span(c.t(), c.at("units"), 0.7))
  const pen = () => {
    const d = draw() * 4 * S
    if (d < S) return [x0 + d, y0]
    if ("#;

//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/legal/pattern.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const primitives: Vec<&str> = vec!["dots", "squares", "lines", "crosses", "circles", "arcs"];
pub const layouts: Vec<&str> = vec!["grid", "radial", "spiral", "rings", "phyllotaxis"];
pub const axes: Vec<&str> = vec!["row", "column", "diagonal", "distance", "angle", "index", "noise"];
pub const orients: Vec<&str> = vec!["fixed", "tangent", "radial"];
pub const emitOrigins: Vec<&str> = vec!["centre", "top-left", "bottom-right", "outline", "cells"];
pub const distributions: Vec<&str> = vec!["rays", "ripples", "spiral", "fan", "flow", "warpgrid", "echoes"];
pub const eases: Vec<&str> = vec!["linear", "ease", "in", "out", "exp", "step"];
pub const morphs: Vec<&str> = vec!["none", "dot-square-cross-line", "dot-square", "dot-cross", "dot-circle-square", "square-cross-line", "dot-line"];
pub type Primitive = String /* (typeof primitives)[number] */; // original: type Primitive = (typeof primitives)[number]
pub type Layout = String /* (typeof layouts)[number] */; // original: type Layout = (typeof layouts)[number]
pub type Axis = String /* (typeof axes)[number] */; // original: type Axis = (typeof axes)[number]
pub type Orient = String /* (typeof orients)[number] */; // original: type Orient = (typeof orients)[number]
pub type EmitOrigin = String /* (typeof emitOrigins)[number] */; // original: type EmitOrigin = (typeof emitOrigins)[number]
pub type Distribution = String /* (typeof distributions)[number] */; // original: type Distribution = (typeof distributions)[number]
pub type Ease = String /* (typeof eases)[number] */; // original: type Ease = (typeof eases)[number]
pub type Morph = String /* (typeof morphs)[number] */; // original: type Morph = (typeof morphs)[number]
pub type Box = String /* { x: number */; // original: type Box = { x: number
pub const logoFits: Vec<&str> = vec!["none", "size", "pixel", "pitch"];
pub type LogoFit = String /* (typeof logoFits)[number] */; // original: type LogoFit = (typeof logoFits)[number]
pub type PatternParams = String /* {
  version: 1
  /** "pattern" fills the field with a layout */; // original: type PatternParams = {
  version: 1
  /** "pattern" fills the field with a layout
pub const minimum: f64 = 0.2;
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LogoItem {
    pub x: String,
    pub y: String,
    pub w: String,
    pub h: String,
}

pub fn logo() -> Vec<LogoItem> {
    vec![
        LogoItem { x: 15, y: 15, w: 10, h: 12.5 },
    ]
}
pub const titleTop: i64 = 197;
pub const cover_SOURCE: &str = r#"{
  logo,
  title: { x: 15, y: titleTop, w: 150, h: 28 },
  /** Inter 34pt, weight 500, line-height 1, −0.03em. */
  titleSize: 34,
  titleBaseline: 222.25,
  /** "Romacode legal": OpenMono 8pt × 1.05, 11px (2.910mm) above the title. */
  labelSize: 8,
  labelCapTop: 205.359,
  form: { x: 15, y: 240, w: 90, h: 42 },
  formSize: 8,
  formTop: 238.315,
  firstRule: 244.665,
  row: 6.35,
  labelColumn: 22,
  rule: 0.2125,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const labelClear: i64 = 16;
pub const fieldBottomMax_SOURCE: &str = r#"cover.labelCapTop - labelClear"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const textX: i64 = 15;
pub const maxElements: i64 = 40000;
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DefaultsItem {
    pub version: String,
    pub mode: String,
    pub emitFrom: String,
    pub distribution: String,
    pub aim: String,
    pub arms: String,
    pub points: String,
    pub sweepFrom: String,
    pub sweepTo: String,
    pub reach: String,
    pub growth: String,
    pub curl: String,
    pub bend: String,
    pub sizeFrom: String,
    pub sizeTo: String,
    pub sizeEase: String,
    pub rotFrom: String,
    pub rotTo: String,
    pub rotEase: String,
    pub easeSteps: String,
    pub morph: String,
    pub morphFrom: String,
    pub morphTo: String,
    pub lineRatio: String,
    pub densityFalloff: String,
    pub stagger: String,
    pub waves: String,
    pub wavePhase: String,
    pub waveAmp: String,
    pub jitterGrowth: String,
    pub cutoffArc: String,
    pub clearRadius: String,
    pub grow: String,
    pub primitive: String,
    pub fill: String,
    pub layout: String,
    pub count: String,
    pub spacing: String,
    pub size: String,
    pub length: String,
    pub weight: String,
    pub nest: String,
    pub rotation: String,
    pub axis: String,
    pub orient: String,
    pub offset: String,
    pub snap: String,
    pub falloff: String,
    pub arc: String,
    pub layer2: String,
    pub layer2Angle: String,
    pub layer2Scale: String,
    pub layer2ShiftX: String,
    pub layer2ShiftY: String,
    pub warpAmp: String,
    pub warpFreq: String,
    pub warpPhase: String,
    pub seed: String,
    pub jitter: String,
    pub dropout: String,
    pub noiseScale: String,
    pub clip: String,
    pub margin: String,
    pub cx: String,
    pub cy: String,
    pub invert: String,
    pub field: String,
    pub clearLogo: String,
    pub align: String,
    pub clearBlock: String,
    pub clearSteps: String,
    pub logoFit: String,
    pub fitSpan: String,
}

pub fn defaults() -> Vec<DefaultsItem> {
    vec![
        DefaultsItem { version: 1, mode: "pattern", emitFrom: "bottom-right", distribution: "ripples", aim: "sweep", arms: 16, points: 2000, sweepFrom: 0, sweepTo: 90, reach: 240, growth: 1.5, curl: 0.5, bend: 30, sizeFrom: 0.3, sizeTo: 2.4, sizeEase: "out", rotFrom: 0, rotTo: 90, rotEase: "linear", easeSteps: 5, morph: "none", morphFrom: 0.15, morphTo: 0.9, lineRatio: 1.6, densityFalloff: 0, stagger: 0, waves: 3, wavePhase: 0, waveAmp: 0, jitterGrowth: 0, cutoffArc: "false", clearRadius: 0, grow: 1, primitive: "squares", fill: "solid", layout: "grid", count: 60, spacing: 4, size: 0.425, length: 3, weight: 0.25, nest: 1, rotation: 0, axis: "row", orient: "fixed", offset: 0, snap: 0, falloff: 0, arc: 90, layer2: "false", layer2Angle: 5, layer2Scale: 1, layer2ShiftX: 0, layer2ShiftY: 0, warpAmp: 0, warpFreq: 1, warpPhase: 0, seed: 1, jitter: 0, dropout: 0, noiseScale: 40, clip: "rect", margin: 0, cx: 0.5, cy: 0.5, invert: "false", field: "{\"x\": 0, \"y\": 0, \"w\": 210, \"h\": 189.3}", clearLogo: 0, align: "free", clearBlock: "false", clearSteps: 1, logoFit: "none", fitSpan: "false" },
    ]
}
pub const presets_SOURCE: &str = r#"[
  // The site's c3 grid: 53 × 48 squares, the outer ones 0.8875mm from the sheet's sides and top, the last row ending at 189.3125mm.
  preset("Romacode grid", { field: { x: 0, y: 0, w: 210.2, h: 189.3125 }, count: 53, cy: 93.1 / 189.3125 }),
  preset("Aligned grid", {
    align: "text",
    // Its last row on the fitted 2.494mm pitch ends at 187.518mm, the last one above 189.3mm.
    field: { x: textX, y: textX, w: 210 - 2 * textX, h: 189.3 - textX },
    clearLogo: 1.5,
    logoFit: "pitch",
    fitSpan: true,
  }),
  preset("Molnár squares", {
    fill: "outline",
    spacing: 12,
    size: 10,
    nest: 5,
    weight: 0.25,
    rotation: 1.5,
    axis: "row",
    jitter: 0.35,
    margin: 15,
    clearLogo: 4,
    seed: 7,
  }),
  preset("Rotating ticks", {
    primitive: "lines",
    spacing: 5,
    length: 4,
    weight: 0.3,
    rotation: 9,
    axis: "distance",
    margin: 15,
    clearLogo: 4,
  }),
  preset("Moiré grids", {
    primitive: "lines",
    spacing: 1.6,
    length: 1.6,
    weight: 0.3,
    count: 200,
    layer2: true,
    layer2Angle: 4,
    clip: "circle",
    margin: 25,
  }),
  preset("Phyllotaxis dots", {
    primitive: "dots",
    layout: "phyllotaxis",
    count: 1600,
    spacing: 2.2,
    size: 1.7,
    falloff: 0.75,
    clip: "circle",
    margin: 15,
  }),
  preset("Concentric rings", {
    primitive: "dots",
    layout: "rings",
    count: 34,
    spacing: 2.6,
    size: 0.9,
    falloff: 0.5,
    clip: "circle",
    margin: 12,
  }),
  p ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const emitterPresets_SOURCE: &str = r#"[
  emitter("Ripple", {
    distribution: "ripples",
    emitFrom: "bottom-right",
    spacing: 3.6,
    growth: 2,
    sizeFrom: 0.3,
    sizeTo: 2.2,
    sizeEase: "out",
    stagger: 1,
  }),
  emitter("Unfold", {
    distribution: "rays",
    emitFrom: "bottom-right",
    arms: 22,
    spacing: 4.5,
    growth: 1.9,
    morph: "dot-square-cross-line",
    morphFrom: 0.08,
    morphTo: 0.85,
    sizeFrom: 0.4,
    sizeTo: 5,
    sizeEase: "in",
    rotFrom: 0,
    rotTo: 135,
    rotEase: "ease",
    orient: "radial",
    stagger: 1,
    weight: 0.3,
    lineRatio: 1.4,
  }),
  emitter("Echoes", {
    distribution: "echoes",
    emitFrom: "centre",
    sweepFrom: 0,
    sweepTo: 360,
    primitive: "squares",
    spacing: 4.2,
    growth: 1.7,
    sizeFrom: 0.3,
    sizeTo: 1.9,
    sizeEase: "linear",
    rotFrom: 0,
    rotTo: 45,
    clearRadius: 2,
  }),
  emitter("Spiral arms", {
    distribution: "spiral",
    emitFrom: "centre",
    arms: 28,
    sweepFrom: 0,
    sweepTo: 360,
    curl: 0.8,
    spacing: 2.6,
    growth: 1.25,
    sizeFrom: 0.3,
    sizeTo: 3,
    sizeEase: "in",
  }),
  emitter("Pixel bloom", {
    distribution: "ripples",
    emitFrom: "cells",
    sweepFrom: -20,
    sweepTo: 110,
    primitive: "squares",
    spacing: 11,
    growth: 1.3,
    sizeFrom: 0.3,
    sizeTo: 1.6,
    densityFalloff: 0.2,
    reach: 260,
    seed: 3,
  }),
  emitter("Fan", {
    distribution: "fan",
    emitFrom: "bottom-right",
    primitive: "squares",
    points: 2 ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns PatternParams).
pub fn normalize(_input: String /* Partial<PatternParams> */) {
    // const p = { ...defaults, ...input, field: { ...defaults.field, ...input.field } }
    //   const pick = <T extends string>(value: T, options: readonly T[], fallback: T) =>
    //     options.includes(value) ? value : fallback
    //   const num = (value: number, lo: number, hi: number, fallback: number) =>
    //     Number.isFinite(value) ? Math.min(hi, Math.max(lo, value)) : fallback
    //   return {
    //     ...p,
    //     version: 1,
    //     primitive: pick(p.primitive, primitives, defaults.primitive),
    //     fill: p.fill === "outline" ? "outline" : "solid",
    //     layout: pick(p.layout, layouts, defaults.layout),
    //     axis: pick(p.axis, axes, defaults.axis),
    //     orient: pick(p.orient, orients, defaults.orient),
    //     clip: p.clip === "circle" ? "circle" : "rect",
    //     count: Math.round(num(p.count, 1, 5000, defaults.count)),
    //     spacing: num(p.spacing, 0.5, 60, defaults.spacing),
    //     size: num(p.size, minimum, 60, defaults.size),
    //     length: num(p.length, minimum, 80, defaults.length),
    //     weight: num(p.weight, minimum, 3, defaults.weight),
    //     nest: Math.round(num(p.nest, 1, 12, 1)),
    //     seed: Math.round(num(p.seed, 0, 1e9, 1)),
    //     jitter: num(p.jitter, 0, 1, 0),
    //     dropout: num(p.dropout, 0, 1, 0),
    //     noiseScale: num(p.noiseScale, 2, 400, defaults.noiseScale),
    //     layer2Scale: num(p.layer2Scale, 0.5, 2, 1),
    //     margin: p.align === "text" ? 0 : num(p.margin, 0, 80, 0),
    //     cx: num(p.cx, 0, 1, 0.5),
    //     cy: num(p.cy, 0, 1, 0.5),
    //     clearLogo: num(p.clearLogo, 0, 30, 0),
    //     align: p.align === "text" ? "text" : "free",
    //     clearBlock: Boolean(p.clearBlock),
    //     clearSteps: Math.round(num(p.clearSteps, 0, 2, 1)),
    //     logoFit: pick(p.logoFit, logoFits, "none"),
    //     fitSpan: Boolean(p.fitSpan),
    //     mode: p.mode === "emitter" ? "emitter" : "pattern",
    //     emitFrom: pick(p.emitFrom, emitOrigins, defaults.emitFrom),
    //     distribution: pick(p.distribution, distributions, defaults.distribution),
    //     aim: p.aim === "outward" ? "outward" : "sweep",
    //     sizeEase: pick(p.sizeEase, eases, defaults.sizeEase),
    //     rotEase: pick(p.rotEase, eases, defaults.rotEase),
    //     morph: pick(p.morph, morphs, defaults.morph),
    //     arms: Math.round(num(p.arms, 1, 360, defaults.arms)),
    //     points: Math.round(num(p.points, 10, 20000, defaults.points)),
    //     reach: num(p.reach, 20, 400, defaults.reach),
    //     growth: num(p.growth, 0.25, 5, 1),
    //     sizeFrom: num(p.sizeFrom, 0, 30, defaults.sizeFrom),
    //     sizeTo: num(p.sizeTo, 0, 30, defaults.sizeTo),
    //     easeSteps: Math.round(num(p.easeSteps, 2, 24, defaults.easeSteps)),
    //     morphFrom: num(p.morphFrom, 0, 1, defaults.morphFrom),
    //     morphTo: num(p.morphTo, 0, 1, defaults.morphTo),
    //     lineRatio: num(p.lineRatio, 0.5, 10, defaults.lineRatio),
    //     densityFalloff: num(p.densityFalloff, 0, 1, 0),
    //     stagger: num(p.stagger, 0, 1, 0),
    //     waves: num(p.waves, 0, 40, defaults.waves),
    //     wavePhase: num(p.wavePhase, -10, 10, 0),
    //     waveAmp: num(p.waveAmp, 0, 1, 0),
    //     jitterGrowth: num(p.jitterGrowth, 0, 1, 0),
    //     clearRadius: num(p.clearRadius, 0, 60, 0),
    //     grow: num(p.grow, 0, 1, 1),
    //     cutoffArc: Boolean(p.cutoffArc),
    // // ... (truncated 4 lines)
}
pub fn renderPattern(_input: String /* Partial<PatternParams> */) {
    // const fit = fitLogo(normalize(input))
    //   const p = alignedGrid(fit.params)
    //   const mark = fit.logo
    //   const clearLogo = fit.clear
    //   const w = p.field.w
    //   const h = p.field.h
    //   const m = p.margin
    //   // Aligned to the text, a grid's first column and row sit with their edges on the field's left and top.
    //   const anchored = p.align === "text" && p.mode === "pattern" && p.layout === "grid"
    //   const centre = anchored
    //     ? { x: p.size / 2 + ((p.count - 1) / 2) * p.spacing, y: p.size / 2 }
    //     : { x: p.cx * w, y: p.cy * h }
    //   const clipRadius = Math.max(0, Math.min(w, h) / 2 - m)
    //   const reach =
    //     p.clip === "circle" ? clipRadius + Math.hypot(w / 2 - centre.x, h / 2 - centre.y) : maxCornerDistance(centre, w, h)
    //   const falloffRadius = p.clip === "circle" ? clipRadius : Math.hypot(w - 2 * m, h - 2 * m) / 2
    //   const exclude =
    //     clearLogo > 0
    //       ? {
    //           x: mark.x - clearLogo - p.field.x,
    //           y: mark.y - clearLogo - p.field.y,
    //           w: mark.w + 2 * clearLogo,
    //           h: mark.h + 2 * clearLogo,
    //         }
    //       : undefined
    //   const block = p.clearBlock
    //     ? {
    //         x0: Math.floor((mark.x - p.field.x) / p.spacing) * p.spacing,
    //         y0: Math.floor((mark.y - p.field.y) / p.spacing) * p.spacing,
    //         x1: (Math.ceil((mark.x + mark.w - p.field.x) / p.spacing - 1e-9) + p.clearSteps) * p.spacing,
    //         y1: (Math.ceil((mark.y + mark.h - p.field.y) / p.spacing - 1e-9) + p.clearSteps) * p.spacing,
    //       }
    //     : undefined
    //   const ink = p.invert ? "#fff" : "#000"
    //   const fills: string[] = []
    //   const strokes: string[] = []
    //   const counter = { drawn: 0 }
    //   const gaps = { right: Infinity, bottom: Infinity }
    //   /** The drawn elements' outer edges on the sheet, in mm (strokes excluded). * /
    //   const bounds = { x0: Infinity, x1: -Infinity, y0: Infinity, y1: -Infinity }
    //
    //   const layers = p.mode === "emitter" ? [] : p.layer2 ? [0, 1] : [0]
    //   layers.forEach((layer) => {
    //     const angle = layer === 1 ? (p.layer2Angle * Math.PI) / 180 : 0
    //     const scale = layer === 1 ? p.layer2Scale : 1
    //     const shift = layer === 1 ? { x: p.layer2ShiftX, y: p.layer2ShiftY } : { x: 0, y: 0 }
    //     const cos = Math.cos(angle)
    //     const sin = Math.sin(angle)
    //     const layerReach = (reach + Math.hypot(shift.x, shift.y)) / scale
    //     const fieldTop = { x: -centre.x, y: -centre.y }
    //     layout(p, layerReach, fieldTop).forEach((point) => {
    //       const k = point.index
    //       const r = (slot: number) => hash(p.seed, layer, k, slot)
    //       if (p.dropout > 0 && r(0) < p.dropout) return
    //
    //       const lx = point.x * scale
    //       const ly = point.y * scale
    //       const baseX = centre.x + lx * cos - ly * sin + shift.x + (r(1) - 0.5) * p.jitter * p.spacing
    //       const phase = (2 * Math.PI * p.warpFreq * baseX) / w + (p.warpPhase * Math.PI) / 180
    //       const slope = (p.warpAmp * 2 * Math.PI * p.warpFreq * Math.cos(phase)) / w
    // // ... (truncated 78 lines)
}
// Original TypeScript signature (returns ).
pub fn fitLogo(_p: PatternParams) {
    // params: PatternParams; logo: Box; clear: number
}
pub fn gridGaps(_p: PatternParams, _box: Box, _clear: f64) {
    // const gap = (origin: number, edge: number) =>
    //     origin + Math.ceil((edge + clear - origin) / p.spacing - 1e-9) * p.spacing - edge
    //   return { right: gap(p.field.x, box.x + box.w), bottom: gap(p.field.y, box.y + box.h) }
}
pub fn patternSVG(_input: String /* Partial<PatternParams> */) {
    // const result = renderPattern(input)
    //   return `<svg xmlns="http://www.w3.org/2000/svg" width="${n(result.width)}mm" height="${n(result.height)}mm" viewBox="0 0 ${n(result.width)} ${n(result.height)}">${result.markup}</svg>`
}
pub fn coverFieldMarkup(_input: String /* Partial<PatternParams> */) {
    // const p = normalize(input)
    //   return `<g transform="translate(${n(p.field.x)} ${n(p.field.y)})">${renderPattern(p).markup}</g>`
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/*
 * Generative cover patterns for the printed legal documents.
 *
 * Pure and deterministic: the same params (including `seed`) always produce the same SVG. No DOM,
 * no imports, so it can move into packages/console/app/src/lib/legal/ unchanged. All lengths are
 * millimetres on an A4 sheet (210 × 297); the output is black on white (or white on black when
 * inverted), with no grey, so it prints with "background graphics" off.
 */

/** Where an emitter's elements come from: a point of the logo, its outline, or the mark's own cells. */
/** Shape sequences an emitter morphs through between `morphFrom` and `morphTo`. */
 y: number; w: number; h: number }
 "emitter" radiates elements out of the cover logo. */
  mode: "pattern" | "emitter"
  emitFrom: EmitOrigin
  distribution: Distribution
  /** Rays and flow streams from several seeds: across the sweep, or straight out from the logo. */
  aim: "sweep" | "outward"
  /** Rays, spiral arms or flow streams per seed. */
  arms: number
  /** Fan points per seed. */
  points: number
  /** The fan of directions, in degrees (0 = right, 90 = down). */
  sweepFrom: number
  sweepTo: number
  /** The distance, in mm, over which size, rotation, morph and waves run from start to end. */
  reach: number
  /** How much the spacing has grown at `reach`: 1 = even, 2 = twice as wide. */
  growth: number
  /** Spiral and warped-grid twist, in degrees per mm of distance. */
  curl: number
  /** Flow streams' S-bend, in degrees. */
  bend: number
  sizeFrom: number
  sizeTo: number
  sizeEase: Ease
  rotFrom: number
  rotTo: number
  rotEase: Ease
  /** The number of steps for the "step" ease. */
  easeSteps: number
  morph: Morph
  morphFrom: number
  morphTo: number
  /** Emitter lines: length as a multiple of the size. */
  lineRatio: number
  /** 0–1: the share of elements left out at `reach`, rising from none at the logo. */
  densityFalloff: number
  /** 0–1: every other ray, ring or echo is offset by this share of half a step. */
  stagger: number
  /** Size waves across `reach`, their phase (0–1) and depth (0–1). */
  waves: number
  wavePhase: number
  waveAmp: number
  /** 0–1: how much of the jitter is held back near the logo and released with distance. */
  jitterGrowth: number
  /** Stop at `reach`, in an arc around the logo, instead of at the field's edge. */
  cutoffArc: boolean
  /** A rounded clear zone around the logo, in mm. */
  clearRadius: number
  /** 0–1: how far out the emitter has grown, as a share of `reach` (1 = all of it). */
  grow: number
  primitive: Primitive
  /** Squares only: solid or outlined. Dots are always solid, circles and arcs always outlined. */
  fill: "solid" | "outline"
  layout: Layout
  /**
   * What `count` means depends on the layout: grid columns, radial spokes, spiral points, rings,
   * or phyllotaxis points.
   */
  count: number
  /** Distance between neighbouring elements, in mm (phyllotaxis: the growth constant). */
  spacing: number
  /** Element size (dots, squares, circles, arcs), in mm. */
  size: number
  /** Line and cross length, in mm. */
  length: number
  /** Stroke weight, in mm. Never below `minimum`. */
  weight: number
  /** Concentric copies of each outlined square, circle or arc. */
  nest: number
  /** Incremental rotation, in degrees per step of `axis`. */
  rotation: number
  axis: Axis
  /** The base orientation before the incremental rotation: fixed, along the circle, or pointing out. */
  orient: Orient
  /** Rotation added to every element, in degrees. */
  offset: number
  /** Round every rotation to a multiple of this, in degrees (0 = off). */
  snap: number
  /** Scale falloff from the centre to the edge: 0.5 halves the outer elements, −0.5 grows them. */
  falloff: number
  /** The arc's span, in degrees. */
  arc: number
  /** A second, transformed copy of the layer, for moiré. */
  layer2: boolean
  layer2Angle: number
  layer2Scale: number
  layer2ShiftX: number
  layer2ShiftY: number
  /** Sine warp of the field: vertical displacement in mm and cycles across the field. */
  warpAmp: number
  warpFreq: number
  warpPhase: number
  seed: number
  /** 0–1: random displacement (of the spacing), rotation (of 90°) and square corners. */
  jitter: number
  /** 0–1: the share of elements left out at random. */
  dropout: number
  /** The size of a noise feature, in mm (axis "noise"). */
  noiseScale: number
  clip: "rect" | "circle"
  /** Inset of the clip shape from the field's edges, in mm. */
  margin: number
  /** The pattern's centre, as a fraction of the field. */
  cx: number
  cy: number
  invert: boolean
  /** Where the field sits on the A4 cover, in mm. */
  field: Box
  /** Clear space around the cover logo, in mm (0 = draw under it). */
  clearLogo: number
  /**
   * "text" frames the field on the cover text's left edge: x = `textX`, the same inset on the right
   * and top, the bottom kept; a grid then starts with its first square's edge on the field's left
   * and top edges (ignoring `cx`/`cy`). "free" uses `field` as given.
   */
  align: "free" | "text"
  /**
   * Empty a grid-snapped block for the logo: every element whose centre falls inside the logo's box,
   * widened right and down to the next grid line of `spacing` (counted from the field's top-left)
   * plus `clearSteps` more grid steps.
   */
  clearBlock: boolean
  clearSteps: number
  /**
   * How the logo meets an aligned grid, so the gap to the nearest column on its right equals the gap
   * to the nearest row below it: "none" keeps the 10 × 12.5mm logo; "size" picks the 10–13mm width
   * whose gaps come closest; "pixel" makes one cell of the 4 × 5 mark one grid step; "pitch" makes
   * the grid step one cell of the 10 × 12.5mm mark (2.5mm). Pattern mode only.
   */
  logoFit: LogoFit
  /**
   * Aligned grids only: stretch the pitch slightly so a whole number of steps spans the field, putting
   * the outer edges of the first and last squares exactly on the field's left and right edges.
   */
  fitS"#;

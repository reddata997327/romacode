//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/go-upsell-art.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { extend } from "@romatui/solid"
//   import { go } from "../logo"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct GoUpsellArtRenderable {
}

impl GoUpsellArtRenderable {
    pub fn new(_ctx: RenderContext, _options: String /* Options = {} */) -> Self {
        Default::default()
    }

    pub fn animate(_value: bool) {
        // animate(value: boolean) {
        //     if (value === this._animate) return
        //     this._animate = value
        //     this.animationFps = value ? FPS : undefined
        //     if (!value) this.elapsed = STILL
        //     this.redraw()
    }
    pub fn background(_value: RGBA) {
        // background(value: RGBA) {
        //     this._background = value
        //     this.redraw()
    }
    pub fn primary(_value: RGBA) {
        // primary(value: RGBA) {
        //     this._primary = value
        //     this.redraw()
    }
    pub fn logoBase(_value: RGBA) {
        // logoBase(value: RGBA) {
        //     this._logoBase = value
        //     this.redraw()
    }
    pub fn logoAnchor(_value: Renderable) {
        // logoAnchor(value: Renderable | undefined) {
        //     this.anchor = value
        //     this.redraw()
    }
    pub fn redraw() {
        // private redraw() {
        //     this.drawnKey = ""
        //     this.requestRender()
    }
    pub fn onAnimationTick(_deltaTime: f64) {
        // onAnimationTick(deltaTime: number) {
        //     this.elapsed = (this.elapsed + deltaTime) % PERIOD
        //     this.requestRender()
    }
    pub fn destroySelf() {
        // destroySelf() {
        //     this.anchor = undefined
        //     this.dist = new Float64Array(0)
        //     this.falloff = new Float64Array(0)
        //     super.destroySelf()
    }
    pub fn field(_width: f64, _height: f64, _logoX: f64, _logoY: f64) {
        // private field(width: number, height: number, logoX: number, logoY: number) {
        //     const key = `${width}x${height}@${logoX},${logoY}`
        //     if (key === this.fieldKey) return
        //     this.fieldKey = key
        //     const centerX = logoX + LOGO_WIDTH / 2
        //     const centerY = logoY + LOGO_HEIGHT / 2
        //     const reach = Math.hypot(Math.max(centerX, width - centerX), Math.max(centerY, height - centerY) * 2) + TAIL
        //     this.reach = reach
        //     if (this.dist.length !== width * height) {
        //       this.dist = new Float64Array(width * height)
        //       this.falloff = new Float64Array(width * height)
        //     }
        //     for (let y = 0; y < height; y++) {
        //       for (let x = 0; x < width; x++) {
        //         const dist = Math.hypot(x + 0.5 - centerX, (y + 0.5 - centerY) * 2)
        //         this.dist[y * width + x] = dist
        //         this.falloff[y * width + x] = Math.max(0, 1 - (dist / (reach * 0.85)) ** 2)
        //       }
        //     }
    }
    pub fn logoPulse(_dist: f64) {
        // private logoPulse(dist: number) {
        //     let peak = 0.04
        //     let glow = 0
        //     for (let i = 0; i < 2; i++) {
        //       const delta = dist - this.logoHeads[i]!
        //       const core = Math.exp(-(Math.abs(delta / 1.2) ** 1.8))
        //       const soft = Math.exp(-(Math.abs(delta / 7) ** 1.6))
        //       const tail = delta < 0 && delta > -7 ? (1 + delta / 7) ** 2.6 : 0
        //       peak += core * 0.65 * this.logoEased[i]!
        //       glow += (soft * 0.16 + tail * 0.22) * this.logoEased[i]!
        //     }
        //     this.peak = Math.min(1, peak)
        //     this.glow = Math.min(1, glow)
    }
    pub fn logoTint(_out: RGBA, _base: RGBA, _glow: f64, _peak: f64) {
        // private logoTint(out: RGBA, base: RGBA, glow: number, peak: number) {
        //     return mix(out, mix(out, base, this._primary, glow), this.white, peak)
    }
    pub fn renderSelf(_buffer: OptimizedBuffer) {
        // renderSelf(buffer: OptimizedBuffer) {
        //     const width = this.width
        //     const height = this.height
        //     if (!this.visible || this.isDestroyed || width <= 0 || height <= 0) return
        //     // Without its own frame buffer (not yet sized) there is nothing safe to write into directly.
        //     if (buffer !== this.frameBuffer) return
        //     const t = this.elapsed
        //     const rgb = this._ctx.capabilities?.rgb === true
        //     const logoX = Math.max(0, Math.floor((width - LOGO_WIDTH) / 2))
        //     const rawLogoY = this.anchor ? this.anchor.screenY - this.screenY : Math.round((height - LOGO_HEIGHT) / 2) - 1
        //     const logoY = Math.max(0, Math.min(Math.max(0, height - LOGO_HEIGHT), rawLogoY))
        //     this.field(width, height, logoX, logoY)
        //     // The frame buffer keeps the last frame, so a still frame is drawn once.
        //     const drawnKey = this._animate ? "" : `${this.fieldKey}:${rgb}`
        //     if (drawnKey && drawnKey === this.drawnKey) return
        //     const breath = (0.5 + 0.5 * Math.sin(t * BREATH_SPEED)) * BREATH_AMP
        //     for (let ring = 0; ring < RINGS; ring++) {
        //       const phase = (t / PERIOD + ring / RINGS - PHASE_OFFSET + 1) % 1
        //       this.ringHeads[ring] = phase * this.reach
        //       this.ringEased[ring] = ease(phase)
        //     }
        //     const logoPhase0 = (t / PERIOD) % 1
        //     const logoPhase1 = (t / PERIOD + 0.5) % 1
        //     this.logoHeads[0] = logoPhase0 * LOGO_REACH
        //     this.logoHeads[1] = logoPhase1 * LOGO_REACH
        //     this.logoEased[0] = ease(logoPhase0)
        //     this.logoEased[1] = ease(logoPhase1)
        //     mix(this.shadow, this._background, this._logoBase, 0.25)
        //
        //     buffer.withBuffers((cells) => {
        //       const stride = cells.width
        //       const rows = Math.min(height, cells.height)
        //       const cols = Math.min(width, stride)
        //       const { char, fg, bg, attributes } = cells
        //       for (let y = 0; y < rows; y++) {
        //         const ly = y - logoY
        //         const inLogoRow = ly >= 0 && ly < LOGO_HEIGHT
        //         for (let x = 0; x < cols; x++) {
        //           const field = y * width + x
        //           const dist = this.dist[field]!
        //           let level = 0
        //           for (let ring = 0; ring < RINGS; ring++) {
        //             const delta = dist - this.ringHeads[ring]!
        //             const crest = Math.abs(delta) < WIDTH ? 0.5 + 0.5 * Math.cos((delta / WIDTH) * Math.PI) : 0
        //             const tail = delta < 0 && delta > -TAIL ? (1 + delta / TAIL) ** 2.3 : 0
        //             level += (crest * AMP + tail * TAIL_AMP) * this.ringEased[ring]!
        //           }
        //           mix(
        //             this.pulse,
        //             this._background,
        //             this._primary,
        //             Math.min(1, (level / RINGS + breath) * this.falloff[field]!) * 0.7,
        //           )
        //
        //           const cell = y * stride + x
        //           const color = cell * 4
        //           const lx = x - logoX
        //           const logo = inLogoRow && lx >= 0 && lx < LOGO_WIDTH ? ly * LOGO_WIDTH + lx : -1
        //           const glyph = logo < 0 ? Glyph.None : (LOGO_GLYPH[logo]! as Glyph)
        //           if (glyph === Glyph.None) {
        // // ... (truncated 45 lines)
    }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Ported from the v1 TUI's Go upsell (bg-pulse-render.ts): rings radiate from the GO logo while a shimmer crosses it.
const PERIOD = 4600
const RINGS = 3
const WIDTH = 3.8
const TAIL = 9.5
const AMP = 0.55
const TAIL_AMP = 0.16
const BREATH_AMP = 0.05
const BREATH_SPEED = 0.0008
// Offset so the background ring emits from the GO center when the logo shimmer peaks.
const PHASE_OFFSET = 0.29
// The frame shown when animations are off.
const STILL = PERIOD * 0.5
// The art ticks at 30 fps; every cell changes each tick.
const FPS = 30
const LOGO_LEFT_WIDTH = go.left[0]?.length ?? 0
const LOGO_LINES = go.left.map((line, index) => line + " " + go.right[index])
const LOGO_WIDTH = LOGO_LINES[0]?.length ?? 0
const LOGO_HEIGHT = LOGO_LINES.length
const LOGO_REACH = Math.hypot(LOGO_WIDTH, LOGO_HEIGHT * 2) + 3
const SPACE = 32
const UPPER_HALF = "▀".codePointAt(0)!

const enum Glyph {
  None,
  Shadow,
  ShadowTop,
  ShadowBottom,
  Block,
  Other,
}
const GLYPHS: Record<string, Glyph> = {
  " ": Glyph.None,
  _: Glyph.Shadow,
  "^": Glyph.ShadowTop,
  "~": Glyph.ShadowBottom,
}

// The logo never changes, so its glyphs and the distance of each half-cell from its centre are fixed.
const LOGO_GLYPH = new Uint8Array(LOGO_WIDTH * LOGO_HEIGHT)
const LOGO_CHAR = new Uint32Array(LOGO_WIDTH * LOGO_HEIGHT)
const LOGO_ATTRIBUTES = new Uint32Array(LOGO_WIDTH * LOGO_HEIGHT)
const LOGO_TOP_DIST = new Float64Array(LOGO_WIDTH * LOGO_HEIGHT)
const LOGO_BOTTOM_DIST = new Float64Array(LOGO_WIDTH * LOGO_HEIGHT)
LOGO_LINES.forEach((line, ly) => {
  Array.from(line).forEach((char, lx) => {
    const index = ly * LOGO_WIDTH + lx
    LOGO_GLYPH[index] = GLYPHS[char] ?? (char === "█" ? Glyph.Block : Glyph.Other)
    LOGO_CHAR[index] = char.codePointAt(0) ?? SPACE
    LOGO_ATTRIBUTES[index] = lx > LOGO_LEFT_WIDTH ? TextAttributes.BOLD : 0
    LOGO_TOP_DIST[index] = Math.hypot(lx + 0.5 - LOGO_WIDTH / 2, ly * 2 - LOGO_HEIGHT)
    LOGO_BOTTOM_DIST[index] = Math.hypot(lx + 0.5 - LOGO_WIDTH / 2, ly * 2 + 1 - LOGO_HEIGHT)
  })
})

type Options = RenderableOptions<GoUpsellArtRenderable> & {
  animate?: boolean
  background?: RGBA
  primary?: RGBA
  logoBase?: RGBA
  /** The logo is centred on this renderable's rows. */
  logoAnchor?: Renderable
}

const clamp = (value: number) => Math.max(0, Math.min(1, value))
const ease = (phase: number) => {
  const envelope = Math.sin(phase * Math.PI)
  return envelope * envelope * (3 - 2 * envelope)
}
const mix = (out: RGBA, a: RGBA, b: RGBA, amount: number) => {
  const t = clamp(amount)
  out.r = a.r + (b.r - a.r) * t
  out.g = a.g + (b.g - a.g) * t
  out.b = a.b + (b.b - a.b) * t
  out.a = 1
  return out
}
const put = (plane: Uint16Array, offset: number, color: RGBA) => {
  const source = color.buffer
  plane[offset] = source[0]!
  plane[offset + 1] = source[1]!
  plane[offset + 2] = source[2]!
  plane[offset + 3] = source[3]!
}

/**
 * Draws into its own frame buffer (`buffered`) through `withBuffers`, so a frame is plain typed-array
 * writes plus one blit instead of a recorded draw call per cell. Ticks on the renderer's shared animation clock
 * only while animating and drawn; a still frame is drawn once and reused until something changes.
 */


declare module "@romatui/solid" {
  interface RomaTuiComponents {
    go_upsell_art: typeof GoUpsellArtRenderable
  }
}

extend({ go_upsell_art: GoUpsellArtRenderable })"#;

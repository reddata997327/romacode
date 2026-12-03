//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/tab-pulse.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { OptimizedBuffer, Renderable, RGBA, type RenderableOptions, type RenderContext } from "@romatui/core"
//   import { extend } from "@romatui/solid"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const clamp_SOURCE: &str = r#"(value: number) => Math.max(0, Math.min(1, value))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const smootherstep_SOURCE: &str = r#"(value: number) => value * value * value * (value * (value * 6 - 15) + 10)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const intensityAt_SOURCE: &str = r#"(index: number, front: number, head: number, tail: number) => {
  const distance = front - index
  return distance < 0 ? smootherstep(clamp(1 + distance / head)) : smootherstep(clamp(1 - distance / tail))
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const coast_SOURCE: &str = r#"(value: number) => {
  const ramp = 0.2
  if (value < ramp) return (value * value) / (2 * ramp * (1 - ramp))
  if (value > 1 - ramp) return 1 - ((1 - value) * (1 - value)) / (2 * ramp * (1 - ramp))
  return (value - ramp / 2) / (1 - ramp)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const completionPulseOpacity_SOURCE: &str = r#"(progress: number) => attackDecay(progress, COMPLETION_ATTACK, 1, 0)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const glowIgnitionLevel_SOURCE: &str = r#"(progress: number) =>
  attackDecay(progress, GLOW_IGNITION_ATTACK, GLOW_IGNITION_PEAK, 1)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const tabFlashIntensity_SOURCE: &str = r#"(index: number, tail: number) => glowIntensityAt(index, tail)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const unreadGlowIntensity_SOURCE: &str = r#"(index: number, width: number, maximumTail = GLOW_TAIL) => {
  const tail = Math.min(maximumTail, Math.max(1, width - 2))
  return glowIntensityAt(index, tail)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn blendTabPulseColor(_output: RGBA, _background: RGBA, _glowColor: RGBA, _runningColor: RGBA, _flashColor: RGBA, _completionColor: RGBA, _glow: f64, _running: f64, _flash: f64, _completion: f64) {
    // if (glow === 0) {
    //     output.r = background.r
    //     output.g = background.g
    //     output.b = background.b
    //   } else {
    //     output.r = background.r + (glowColor.r - background.r) * glow
    //     output.g = background.g + (glowColor.g - background.g) * glow
    //     output.b = background.b + (glowColor.b - background.b) * glow
    //   }
    //   if (running !== 0) {
    //     output.r += (runningColor.r - output.r) * running
    //     output.g += (runningColor.g - output.g) * running
    //     output.b += (runningColor.b - output.b) * running
    //   }
    //   if (flash !== 0) {
    //     output.r += (flashColor.r - output.r) * flash
    //     output.g += (flashColor.g - output.g) * flash
    //     output.b += (flashColor.b - output.b) * flash
    //   }
    //   if (completion !== 0) {
    //     output.r += (completionColor.r - output.r) * completion
    //     output.g += (completionColor.g - output.g) * completion
    //     output.b += (completionColor.b - output.b) * completion
    //   }
}
pub fn TabPulse(_props______top___number___width___number___edge____above_____below____enabled___boolean___active__boolean___outerActive___boolean___promptPulse___number___outerPromptPulse___number___complete___boolean___outerComplete___boolean___glow___boolean___outerGlow___boolean___color__RGBA___outerColor___RGBA___glowColor___RGBA___outerGlowColor___RGBA___glowTail___number___outerGlowTail___number___flashColor___RGBA___outerFlashColor___RGBA___flashTail___number___completionColor___RGBA___outerCompletionColor___RGBA___backgroundColor__RGBA___onLevel____level__number_____void__: String) {
    // return (
    //     <tab_pulse
    //       position="absolute"
    //       top={props.top}
    //       edge={props.edge}
    //       zIndex={0}
    //       width={props.width ?? "100%"}
    //       enabled={props.enabled ?? true}
    //       active={props.active}
    //       outerActive={props.outerActive ?? props.active}
    //       promptPulse={props.promptPulse ?? 0}
    //       outerPromptPulse={props.outerPromptPulse ?? props.promptPulse ?? 0}
    //       complete={props.complete ?? false}
    //       outerComplete={props.outerComplete ?? props.complete ?? false}
    //       glow={props.glow ?? false}
    //       outerGlow={props.outerGlow ?? props.glow ?? false}
    //       color={props.color}
    //       outerColor={props.outerColor ?? props.color}
    //       glowColor={props.glowColor ?? props.color}
    //       outerGlowColor={props.outerGlowColor ?? props.glowColor ?? props.color}
    //       glowTail={props.glowTail ?? GLOW_TAIL}
    //       outerGlowTail={props.outerGlowTail ?? props.glowTail ?? GLOW_TAIL}
    //       flashColor={props.flashColor ?? props.color}
    //       outerFlashColor={props.outerFlashColor ?? props.flashColor ?? props.outerColor ?? props.color}
    //       flashTail={props.flashTail}
    //       outerFlashTail={props.flashTail}
    //       completionColor={props.completionColor ?? props.color}
    //       outerCompletionColor={props.outerCompletionColor ?? props.completionColor ?? props.outerColor ?? props.color}
    //       backgroundColor={props.backgroundColor}
    //       onLevel={props.onLevel}
    //     />
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type TabPulseOptions = RenderableOptions<TabPulseRenderable> & {
  edge?: "above" | "below"
  enabled?: boolean
  active?: boolean
  outerActive?: boolean
  promptPulse?: number
  outerPromptPulse?: number
  complete?: boolean
  outerComplete?: boolean
  glow?: boolean
  outerGlow?: boolean
  color?: RGBA
  outerColor?: RGBA
  glowColor?: RGBA
  outerGlowColor?: RGBA
  glowTail?: number
  outerGlowTail?: number
  flashColor?: RGBA
  outerFlashColor?: RGBA
  flashTail?: number
  outerFlashTail?: number
  completionColor?: RGBA
  outerCompletionColor?: RGBA
  backgroundColor?: RGBA
  /** Reports the running sweep's intensity at the tab number's cell, quantized; 0 when idle. */
  onLevel?: (level: number) => void
}

const RUN_DURATION = 2_800
const RUN_ATTACK = 450
const RUN_HEAD = 4
const RUN_TAIL = 18
const RUN_FADE_OUT = 500
const COMPLETION_DURATION = 1_200
const COMPLETION_ATTACK = 0.12
const COMPLETION_OPACITY = 0.18
const EDGE_FLASH_DURATION = 800
const EDGE_FLASH_ATTACK = 0.1
const EDGE_FLASH_OPACITY = 0.1
const PROMPT_FLASH_SCALE = 2
const GLOW_IGNITION_DURATION = 600
const GLOW_IGNITION_PEAK = 1.5
const GLOW_IGNITION_ATTACK = 0.3
const GLOW_FADE_OUT = 200
const GLOW_RELEASE_DURATION = 900
const GLOW_RELEASE_ATTACK = 0.12
const GLOW_RELEASE_PEAK = 1.25
const GLOW_TAIL = 12
const GLOW_OPACITY = 0.16
const DEFAULT_FOREGROUND = RGBA.defaultForeground()
// The sweep front crosses a 32-cell tab at up to about 24 cells per second, so 20 fps steps it about a cell at a time.
const PULSE_FPS = 20
const fadeOut = (progress: number) => 1 - smootherstep(progress)
/** Rise to peak over the attack fraction, then settle to rest over the remainder. */
const attackDecay = (progress: number, attack: number, peak: number, rest: number) =>
  progress < attack
    ? peak * smootherstep(clamp(progress / attack))
    : peak - (peak - rest) * smootherstep(clamp((progress - attack) / (1 - attack)))
const glowIntensityAt = (index: number, tail: number) => smootherstep(clamp(1 - Math.max(0, index - 1) / tail))
/** How far a resolving glow has diffused: the resting tail spreads across the full width as it thins away. */
const glowReleaseSpread = (progress: number, tail: number, width: number) => tail + smootherstep(progress) * width
// The resting glow drains away over this leading fraction of the release, i.e. the old 200ms fade.
const GLOW_RELEASE_DRAIN_FRACTION = GLOW_FADE_OUT / GLOW_RELEASE_DURATION
const glowReleaseDrain = (progress: number) => fadeOut(clamp(progress / GLOW_RELEASE_DRAIN_FRACTION))
/** The diffusing glow swells gently above its resting level, then decays to nothing. */
const glowReleaseSwell = (progress: number) => attackDecay(progress, GLOW_RELEASE_ATTACK, GLOW_RELEASE_PEAK, 0)


/** A one-shot animation clock: level() follows shape over duration, scaled by the value passed to start. */
class Envelope {
  private clock: number | undefined
  private scale = 1

  constructor(
    private duration: number,
    private shape: (progress: number) => number,
  ) {}

  start(scale = 1) {
    if (this.clock !== undefined) return
    this.clock = 0
    this.scale = scale
  }

  restart(scale = 1) {
    this.clock = 0
    this.scale = scale
  }

  stop() {
    this.clock = undefined
  }

  advance(delta: number) {
    if (this.clock === undefined) return
    this.clock += delta
    if (this.clock >= this.duration) this.clock = undefined
  }

  get active() {
    return this.clock !== undefined
  }

  level() {
    return this.clock === undefined ? 0 : this.scale * this.shape(this.clock / this.duration)
  }
}

type GateStage = {
  duration: number
  shape: (progress: number) => number
}

/**
 * A gated animation stage, in the synthesizer sense: trigger runs the attack shape and holds
 * sustain at 1; release fades out from whatever level the stage had at note-off. Sustain is
 * motionless, so only the attack and release phases count as animating.
 */
class GatedEnvelope {
  private phase: "idle" | "attack" | "sustain" | "release"
  private phaseClock = 0
  // Level captured at note-off; only meaningful while releasing.
  private releaseScale = 1

  constructor(
    private attackStage: GateStage,
    private releaseStage: GateStage,
    initial: "idle" | "sustain" = "idle",
  ) {
    this.phase = initial
  }

  /** Note-on: run the attack from silence and hold sustain. */
  trigger() {
    this.phase = "attack"
    this.phaseClock = 0
  }

  /** Note-off: fade out from the current level. */
  release() {
    if (this.phase === "idle") return
    this.releaseScale = this.level
    this.phase = "release"
    this.phaseClock = 0
  }

  /** Halt mid-motion without a fade, e.g. when animations are disabled. */
  settle(phase: "idle" | "sustain") {
    this.phase = phase
    this.phaseClock = 0
  }

  advance(delta: number) {
    if (this.phase === "idle" || this.phase === "sustain") return
    this.phaseClock += delta
    const duration = this.phase === "attack" ? this.attackStage.duration : this.releaseStage.duration
    if (this.phaseClock < duration) return
    this.phase = this.phase === "attack" ? "sustain" : "idle"
    this.phaseClock = 0
  }

  get level() {
    if (this.phase === "idle") return 0
    if (this.phase === "sustain") return 1
    if (this.phase === "attack") return this.attackStage.shape(this.phaseClock / this.attackStage.duration)
    return this.releaseScale * this.releaseStage.shape(this.phaseClock / this.releaseStage.duration)
  }

  get animating() {
    return this.phase === "attack" || this.phase === "release"
  }

  get idle() {
    return this.phase === "idle"
  }

  get releaseProgress() {
    return this.phase === "release" ? this.phaseClock / this.releaseStage.duration : undefined
  }

  get noteOffLevel() {
    return this.releaseScale
  }
}

type PulseStateOptions = {
  enabled: boolean
  active: boolean
  promptPulse: number
  complete: boolean
  glow: boolean
}

class PulseState {
  private enabled: boolean
  private active: boolean
  private promptPulse: number
  pr"#;

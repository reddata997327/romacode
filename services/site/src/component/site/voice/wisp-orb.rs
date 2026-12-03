//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/voice/wisp-orb.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum OrbState {
    Sleeping,
    Connecting,
    Listening,
    Thinking,
    Speaking,
    Error,
}
impl OrbState {
    pub fn as_str(&self) -> &'static str {
        match self {
            OrbState::Sleeping => "sleeping",
            OrbState::Connecting => "connecting",
            OrbState::Listening => "listening",
            OrbState::Thinking => "thinking",
            OrbState::Speaking => "speaking",
            OrbState::Error => "error",
        }
    }
}
#[derive(Debug, Clone, Default)]
pub struct OrbSim {
}

impl OrbSim {
    pub fn step(_dt: f64, _user: f64, _agent: f64, _next: OrbState, _reduceMotion: bool) {
        // step(dt: number, user: number, agent: number, next: OrbState, reduceMotion: boolean) {
        //     const h = clamp(Number.isFinite(dt) ? dt : 0, 0, 0.25)
        //     if (!this.initialized) {
        //       this.state = next
        //       this.mix = { ...mixTarget(next) }
        //       this.tintBase = [...palettes[next][0]]
        //       this.tintCore = [...palettes[next][1]]
        //       this.scale = { x: isRest(next) ? tuning.restScale : 1, v: 0 }
        //       this.initialized = true
        //     } else if (next !== this.state) {
        //       if (this.state === "connecting" && next !== "sleeping" && next !== "error") {
        //         this.swirlVelocity = Math.min(this.swirlVelocity + 1.1 * TAU * 0.62, 14)
        //         this.pourProgress = 0
        //       }
        //       if (isRest(this.state) && !isRest(next)) {
        //         this.gatherFrom = this.scale.x
        //         this.wakeAge = 0
        //         this.swirlVelocity = Math.min(this.swirlVelocity + 2.35, 14)
        //       }
        //       if (!isRest(this.state) && isRest(next)) {
        //         this.sleepAge = 0
        //         this.coolEmber = Math.min(
        //           Math.max(this.coolEmber, 0.4 + 0.36 * clamp(Math.max(this.user.energy, this.agent.energy), 0, 1)),
        //           0.84,
        //         )
        //       }
        //       if (next === "connecting" && this.mix.comet < 0.02) this.ignition = 0
        //       this.state = next
        //       this.stateElapsed = 0
        //     }
        //     this.reduceMotion = reduceMotion
        //     this.renderDt = Math.min(this.renderDt + h, 0.25)
        //     this.pending += h
        //     while (this.pending >= STEP) {
        //       this.pending -= STEP
        //       this.tick(clamp(user, 0, 1), clamp(agent, 0, 1))
        //     }
    }
    pub fn tick(_userRaw: f64, _agentRaw: f64) {
        // private tick(userRaw: number, agentRaw: number) {
        //     const h = STEP
        //     const target = mixTarget(this.state)
        //     for (const key of mixKeys) {
        //       const s = { x: this.mix[key], v: this.mixVel[key] ?? 0 }
        //       settle(s, target[key], mixDurations[key], h)
        //       this.mix[key] = s.x
        //       this.mixVel[key] = s.v
        //     }
        //     const rm = this.reduceMotion
        //     const still: [number, number] =
        //       this.state === "listening" ? [0.36, 0] : this.state === "speaking" ? [0, 0.42] : [0, 0]
        //     const u = rm ? still[0] : userRaw * this.mix.uGain
        //     const a = rm ? still[1] : agentRaw * this.mix.aGain
        //     stepVoice(this.user, u, h)
        //     stepVoice(this.agent, a, h)
        //     const rimAlpha = 1 - Math.exp(-h / 0.18)
        //     this.rimUser += (ws(0.02, 0.3, this.user.level) - this.rimUser) * rimAlpha
        //     this.rimAgent += (ws(0.02, 0.3, this.agent.level) - this.rimAgent) * rimAlpha
        //
        //     // `WispPowerSim.tick`: the wake bloom and the hang-up contraction.
        //     if (this.wakeAge >= 0) {
        //       this.wakeAge += h
        //       if (this.wakeAge < 0.035) settle(this.scale, Math.max(this.gatherFrom - 0.038, 0.5), 0.042, h)
        //       else settle(this.scale, 1, 0.36, h)
        //       if (this.wakeAge >= 0.52 && Math.abs(this.scale.x - 1) < 8e-4) this.wakeAge = -1
        //     } else {
        //       settle(this.scale, isRest(this.state) ? tuning.restScale : 1, isRest(this.state) ? 0.42 : 0.36, h)
        //     }
        //     if (this.sleepAge >= 0) {
        //       this.sleepAge += h
        //       if (this.sleepAge >= 0.68) this.sleepAge = -1
        //     }
        //     if (this.coolEmber > 0) {
        //       this.coolEmber *= Math.exp(-h / 0.22)
        //       if (this.coolEmber < 1e-3) this.coolEmber = 0
        //     }
        //
        //     const speech = ws(0.03, 0.22, this.user.level + this.agent.level)
        //     this.duck += (clamp(0.55 * speech, 0, 1) - this.duck) * (1 - Math.exp(-h / 0.16))
        //     const gate = clamp(0.25 + 0.75 * this.mix.live, 0, 1)
        //     tickTrace(this.userTrace, this.user, gate, h)
        //     tickTrace(this.agentTrace, this.agent, gate, h)
        //
        //     const [goalBase, goalCore] = palettes[this.state]
        //     const w = TAU / 0.34
        //     const decay = Math.exp(-w * h)
        //     for (let c = 0; c < 3; c++) {
        //       const yb = this.tintBase[c] - goalBase[c]
        //       const cb = this.tintBaseVel[c] + w * yb
        //       this.tintBase[c] = goalBase[c] + (yb + cb * h) * decay
        //       this.tintBaseVel[c] = (this.tintBaseVel[c] - w * cb * h) * decay
        //       const yc = this.tintCore[c] - goalCore[c]
        //       const cc = this.tintCoreVel[c] + w * yc
        //       this.tintCore[c] = goalCore[c] + (yc + cc * h) * decay
        //       this.tintCoreVel[c] = (this.tintCoreVel[c] - w * cc * h) * decay
        //     }
        //
        //     this.time += h
        //     this.stateElapsed += h
        // // ... (truncated 25 lines)
    }
    pub fn frame() {
        // frame() {
        //     const dt = clamp(this.renderDt, 0, 0.25)
        //     this.renderDt = 0
        //     return {
        //       dt,
        //       comet: this.cometAngle,
        //       ignition: this.ignition,
        //       pour: this.pourProgress,
        //     }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OrbLook {
    pub edge: Option<f64>,
    pub wrap: Option<bool>,
    pub key: Option<f64>,
    pub limb: Option<f64>,
    pub bare: Option<bool>,
    pub halo: Option<f64>,
    pub gain: Option<f64>,
}
#[derive(Debug, Clone, Default)]
pub struct OrbRenderer {
}

impl OrbRenderer {
    pub fn new(_private_canvas__HTMLCanvasElement: String, ____The_lens_diameter_and_dot_pitch: String, _CSS_px__Wisp_s_are_88_and_2_2_pt______private_diameter__number: String, _private_pitch__number: String, _private_look__OrbLook_____: String) -> Self {
        Default::default()
    }

    pub fn draw(_sim: OrbSim, _dark: bool, _shadow___0_5: String, _solid___0: String) {
        // draw(sim: OrbSim, dark: boolean, shadow = 0.5, solid = 0) {
        //     const f = sim.frame()
        //     const dpr = Math.min(window.devicePixelRatio || 1, 2)
        //     const box = this.canvas.clientWidth
        //     const size = Math.round(box * dpr)
        //     if (this.canvas.width !== size) {
        //       this.canvas.width = size
        //       this.canvas.height = size
        //     }
        //     const ctx = this.ctx
        //     ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
        //     ctx.clearRect(0, 0, box, box)
        //     ctx.translate(box / 2, box / 2)
        //
        //     const rm = sim.reduceMotion
        //     const scale = clamp(sim.scale.x, 0.5, 1.08)
        //     const radius = Math.max(this.diameter * 0.5 * scale, 4)
        //     const pitch = this.pitch
        //     const cols = this.cols
        //     const off = (cols - 1) * 0.5
        //     const maxR2 = Math.max(1 - 0.85 / radius, 0) ** 2
        //     const look = this.look
        //     const edge = look.edge ?? 0
        //     const keyLight = look.key ?? 0
        //     const limb = look.limb ?? 0
        //     const still = rm || f.dt <= 0
        //     const fastFall = still ? 0 : Math.exp(-f.dt / Math.max(0.045 + 0.04 * tuning.phosphor, 0.015))
        //     const slowFall = still ? 0 : Math.exp(-f.dt / Math.max(0.14 + 0.58 * tuning.phosphor, 0.05))
        //     const trail = clamp(0.18 + 0.34 * tuning.phosphor, 0, 0.72)
        //     const ambient = sim.ambientGlow * tuning.glow
        //
        //     // The glass floats on layered, low-opacity shadows like the site's pop-ups: each a Gaussian blur
        //     // a little further down. Canvas shadows ignore the transform, so they're scaled to device pixels.
        //     // On a dark page a faint, wider one is enough.
        //     const layers = dark
        //       ? [
        //           [1, 2, 0.35],
        //           [6, 16, 0.3],
        //         ]
        //       : [
        //           [1, 2, 0.06],
        //           [2, 5, 0.06],
        //           [6, 14, 0.07],
        //           [12, 28, 0.05],
        //         ]
        //     // 0 removes it; up to 0.5 it fades in at the designed size; past that it darkens and spreads a
        //     // little (blur and drop × 1.4 at 1), so even full strength stays soft.
        //     const strength = clamp(shadow, 0, 1) * 2
        //     const spread = 1 + 0.4 * Math.max(strength - 1, 0)
        //     ctx.save()
        //     ctx.fillStyle = "rgb(16,16,16)"
        //     for (const [y, blur, alpha] of strength > 0.001 && !look.bare ? layers : []) {
        //       ctx.shadowColor = `rgba(0,0,0,${Math.min(alpha * strength, dark ? 0.8 : 0.3)})`
        //       ctx.shadowBlur = blur * spread * dpr
        //       ctx.shadowOffsetY = y * spread * dpr * scale
        //       ctx.beginPath()
        //       ctx.arc(0, 0, radius - 0.5, 0, TAU)
        //       ctx.fill()
        //     }
        //     ctx.restore()
        // // ... (truncated 336 lines)
    }
    // Original TypeScript signature (returns 1
                const pull = rise * (1 - ws(0.12, 0.68, age)) * sim.coolEmber
                pArg += 0.95 * pull * Math.sin(3.4 * rho + 6.8 * age)
                const k = rise * sim.coolEmber * (0.24 + 0.76 * z * z) * 1.15
                pFlat += 0.2 * k
                pWave += 0.8 * k
              }
            }
    
            // The user's ribbon enters from the left.
            past(sim.userTrace, (nx + 1) * 0.5 * 0.24, p)
            const uAmp = p[0],
              uH1 = p[1]
            const onsetU = uKick === 0 ? 0 : Math.sin(Math.sqrt((nx + 0.42) ** 2 + ny * ny) * 9.5 - phase * 2.3) * uKick
            const uu = nx * cosUx + z * sinUx
            const uv = ny * cosUy - z * sinUy
            const waveU =
              Math.sin(5.1 * (uu + uv * 0.46) + phase * 1.12 + onsetU + 1.15 * uH1 + argU + pArg) *
              Math.cos(5.1 * (uv - uu * 0.34) - phase * 0.82)
            const bodyU = pow01(Math.max(0.5 + 0.5 * waveU, 0), tuning.contrast)
            const reachU = 1 - 0.34 * ws(-0.25, 0.95, nx) * (1 - Math.min(uAmp, 1))
    
            // The agent's counter-rotating ribbon enters from the right.
            past(sim.agentTrace, (1 - nx) * 0.5 * 0.24, p)
            const aAmp = p[0],
              aH1 = p[1]
            const onsetA = aKick === 0 ? 0 : Math.sin(Math.sqrt((nx - 0.42) ** 2 + ny * ny) * 9.5 - phase * 2.1) * aKick
            const au = nx * cosAx + z * sinAx
            const av = ny * cosAy - z * sinAy
            const waveA =
              Math.sin(4.9 * (au - av * 0.44) - phase * 1.08 + onsetA + 1.15 * aH1 + argA - 0.72 * pArg) *
              Math.cos(4.9 * (av + au * 0.36) + phase * 0.78)
            const bodyA = pow01(Math.max(0.5 + 0.5 * waveA, 0), tuning.contrast)
            const reachA = 1 - 0.34 * ws(-0.25, 0.95, -nx) * (1 - Math.min(aAmp, 1))
    
            // `specialLight`: the ignition spiral and pour, error, and the sleeping ember.
            let special = 0
            if (cometMix > 0.005 || f.pour >= 0)).
    pub fn ws(_0: String, _0_075: String, _age: String) {
        // ws(0, 0.075, age) : 1
        //             const pull = rise * (1 - ws(0.12, 0.68, age)) * sim.coolEmber
        //             pArg += 0.95 * pull * Math.sin(3.4 * rho + 6.8 * age)
        //             const k = rise * sim.coolEmber * (0.24 + 0.76 * z * z) * 1.15
        //             pFlat += 0.2 * k
        //             pWave += 0.8 * k
        //           }
        //         }
        //
        //         // The user's ribbon enters from the left.
        //         past(sim.userTrace, (nx + 1) * 0.5 * 0.24, p)
        //         const uAmp = p[0],
        //           uH1 = p[1]
        //         const onsetU = uKick === 0 ? 0 : Math.sin(Math.sqrt((nx + 0.42) ** 2 + ny * ny) * 9.5 - phase * 2.3) * uKick
        //         const uu = nx * cosUx + z * sinUx
        //         const uv = ny * cosUy - z * sinUy
        //         const waveU =
        //           Math.sin(5.1 * (uu + uv * 0.46) + phase * 1.12 + onsetU + 1.15 * uH1 + argU + pArg) *
        //           Math.cos(5.1 * (uv - uu * 0.34) - phase * 0.82)
        //         const bodyU = pow01(Math.max(0.5 + 0.5 * waveU, 0), tuning.contrast)
        //         const reachU = 1 - 0.34 * ws(-0.25, 0.95, nx) * (1 - Math.min(uAmp, 1))
        //
        //         // The agent's counter-rotating ribbon enters from the right.
        //         past(sim.agentTrace, (1 - nx) * 0.5 * 0.24, p)
        //         const aAmp = p[0],
        //           aH1 = p[1]
        //         const onsetA = aKick === 0 ? 0 : Math.sin(Math.sqrt((nx - 0.42) ** 2 + ny * ny) * 9.5 - phase * 2.1) * aKick
        //         const au = nx * cosAx + z * sinAx
        //         const av = ny * cosAy - z * sinAy
        //         const waveA =
        //           Math.sin(4.9 * (au - av * 0.44) - phase * 1.08 + onsetA + 1.15 * aH1 + argA - 0.72 * pArg) *
        //           Math.cos(4.9 * (av + au * 0.36) + phase * 0.78)
        //         const bodyA = pow01(Math.max(0.5 + 0.5 * waveA, 0), tuning.contrast)
        //         const reachA = 1 - 0.34 * ws(-0.25, 0.95, -nx) * (1 - Math.min(aAmp, 1))
        //
        //         // `specialLight`: the ignition spiral and pour, error, and the sleeping ember.
        //         let special = 0
        //         if (cometMix > 0.005 || f.pour >= 0) {
        //           const theta = Math.acos(clamp(dot3(n, SPIRAL_AXIS), -1, 1))
        //           const phi = Math.atan2(dot3(n, SPIRAL_E2), dot3(n, SPIRAL_E1))
        //           if (cometMix > 0.005) special += cometMix * ignition(rm, n, theta, phi, f.comet, f.ignition, sim.time)
        //           if (f.pour >= 0) {
        //             const fade = ws(0, 0.24, f.pour) * (1 - ws(0.46, 1, f.pour))
        //             special += fade * bump(theta - 1.48, 0.18 + 0.85 * f.pour) * 0.54 * (0.38 + 0.62 * ws(-0.35, 0.55, z))
        //           }
    }
    // Original TypeScript signature (returns 1
            const lambert = Math.max(dot3(n, KEY), 0)
            const lit = 1 + keyLight * (0.12 + 1.3 * Math.pow(lambert, 1.4) - 1)
            const dim = 1 - limb * (1 - (0.3 + 0.7 * z))
            const light = fall * lit * dim * (look.gain ?? 1)
            const dotA = Math.min(
              (floorAlpha + (0.96 - floorAlpha) * pow01(pp, 0.88 * (1.4 - 0.4 * fresh))) * mask * light,
              1,
            )
            const shrink = 1 + (0.82 + 0.18 * fresh - 1) * ws(0.03, 0.2, pp)
            const grow = (0.35 + 0.65 * fall) * (1 + keyLight * (0.82 + 0.3 * lambert - 1)) * spacing
            const dotR = (0.25 + 0.17 * pow01(pp, 0.6)) * shrink * pitch * (tuning.dotSize / 0.78) * grow
            const haloA =
              pp > 0.04
                ? clamp(0.132 * pp * pp * mask * light * (look.halo ?? 1) * clamp(tuning.glow / 0.42, 0, 3), 0, 0.85)
                : 0
            const rgb = mix3(base, core, clamp(pp * pp * 1.1, 0, 0.9) * (0.3 + 0.7 * fresh))
            if (dotA <= 0.002) continue
            const g = Math.round(luma(rgb) * 255)
            if (haloA > 0.003)).
    pub fn ws(_1___edge: String, _1: String, _r: String) {
        // ws(1 - edge, 1, r) : 1
        //         const lambert = Math.max(dot3(n, KEY), 0)
        //         const lit = 1 + keyLight * (0.12 + 1.3 * Math.pow(lambert, 1.4) - 1)
        //         const dim = 1 - limb * (1 - (0.3 + 0.7 * z))
        //         const light = fall * lit * dim * (look.gain ?? 1)
        //         const dotA = Math.min(
        //           (floorAlpha + (0.96 - floorAlpha) * pow01(pp, 0.88 * (1.4 - 0.4 * fresh))) * mask * light,
        //           1,
        //         )
        //         const shrink = 1 + (0.82 + 0.18 * fresh - 1) * ws(0.03, 0.2, pp)
        //         const grow = (0.35 + 0.65 * fall) * (1 + keyLight * (0.82 + 0.3 * lambert - 1)) * spacing
        //         const dotR = (0.25 + 0.17 * pow01(pp, 0.6)) * shrink * pitch * (tuning.dotSize / 0.78) * grow
        //         const haloA =
        //           pp > 0.04
        //             ? clamp(0.132 * pp * pp * mask * light * (look.halo ?? 1) * clamp(tuning.glow / 0.42, 0, 3), 0, 0.85)
        //             : 0
        //         const rgb = mix3(base, core, clamp(pp * pp * 1.1, 0, 0.9) * (0.3 + 0.7 * fresh))
        //         if (dotA <= 0.002) continue
        //         const g = Math.round(luma(rgb) * 255)
        //         if (haloA > 0.003) {
        //           ctx.fillStyle = fill(g, haloA)
        //           ctx.beginPath()
        //           ctx.arc(cx, cy, dotR * 2, 0, TAU)
        //           ctx.fill()
    }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The voice orb from Romacode Mobile's Living Orb call (romacode-ios `Romacode/Voice/WispOrb.metal`
// and `WispOrbSim.swift`, themselves a port of Wisp's `wisp-orb` crate): a dark glass lens over a
// lattice of LED dots, lit by the wave traces of both voices with a fast and a slow phosphor per dot.
// The 240 Hz simulation and the per-dot light are ported line for line where they are kept; the
// refractive gaze, tool choreography and the blinking personalities are left out. Dots are drawn
// with Canvas 2D, one halo and one dot each, as the Metal fragment does.

const STEP = 1 / 240
const TAU = Math.PI * 2
const TRACE = 64
const SPEEDS = [0.8, 1.25, 1.85, 2.6]
const BASE0 = 0.55
const USER_SEEDS = [0.15, 1.72, 3.31, 4.64]
const AGENT_SEEDS = [2.42, 0.63, 5.12, 1.91]
const SPIRAL_AXIS = [-0.2592, 0.8674, 0.4249]
const SPIRAL_E1 = [0.9585, 0.1798, 0.2214]
const SPIRAL_AXIS_B = [0.3124, 0.8486, 0.4269]
const SPIRAL_E1_B = [0.941, -0.2215, -0.2558]
const USER_BASE = [0.6, 0.9, 0.98]
const USER_CORE = [0.96, 0.99, 1.0]
const AGENT_BASE = [0.44, 0.91, 0.68]
const AGENT_CORE = [0.99, 0.93, 0.72]
const FRINGE = [1.0, 0.95, 0.78]

// Wisp's `OrbTuning` defaults (WispOrbTunables.swift).
const tuning = {
  contrast: 2.6,
  brightness: 1.15,
  response: 2.9,
  interference: 0.68,
  phosphor: 0.62,
  dotSize: 0.78,
  glow: 0.42,
  restScale: 0.76,
}

const ws = (a: number, b: number, x: number) => {
  const t = Math.min(Math.max((x - a) / (b - a), 0), 1)
  return t * t * (3 - 2 * t)
}
const bump = (d: number, w: number) => Math.exp(-(d / w) * (d / w))
const clamp = (v: number, lo: number, hi: number) => Math.min(Math.max(v, lo), hi)
const pow01 = (x: number, y: number) => (x <= 1e-6 ? 0 : x >= 1 ? 1 : Math.pow(x, y))
const spow = (x: number, y: number) => (x <= 0 ? 0 : Math.pow(x, y))
const mix3 = (a: number[], b: number[], t: number) => {
  const k = clamp(t, 0, 1)
  return [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
}
const dot3 = (a: number[], b: number[]) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
const cross3 = (a: number[], b: number[]) => [
  a[1] * b[2] - a[2] * b[1],
  a[2] * b[0] - a[0] * b[2],
  a[0] * b[1] - a[1] * b[0],
]
const SPIRAL_E2 = cross3(SPIRAL_AXIS, SPIRAL_E1)
const SPIRAL_E2_B = cross3(SPIRAL_AXIS_B, SPIRAL_E1_B)

/** Critically damped spring, integrated analytically (`WispSpring`). */
function settle(s: { x: number; v: number }, target: number, duration: number, h: number) {
  const w = TAU / Math.max(duration, 1e-3)
  const y = s.x - target
  const c = s.v + w * y
  const decay = Math.exp(-w * h)
  s.x = target + (y + c * h) * decay
  s.v = (s.v - w * c * h) * decay
}

/** 35 ms attack / 95 ms release envelope, onset kick and band follower (`WispVoiceChannel`). */
function voice() {
  return { level: 0, reservoir: 0, energy: 0, kick: 0, kickVelocity: 0, band: 0 }
}
function stepVoice(v: ReturnType<typeof voice>, raw: number, h: number) {
  const previous = v.level
  v.level += (raw - v.level) * (1 - Math.exp(-h / (raw > v.level ? 0.035 : 0.095)))
  const rise = Math.max((v.level - previous) / h, 0)
  v.reservoir = Math.max(v.reservoir + (1.75 * v.level * v.level - v.reservoir / 1.8) * h, 0)
  v.energy = 1 - Math.exp(-v.reservoir * 1.45)
  const w = TAU * 1.3
  v.kickVelocity += (-w * w * v.kick - 2 * 0.22 * w * v.kickVelocity + 15 * rise + 2.2 * v.level) * h
  v.kick = clamp(v.kick + v.kickVelocity * h, -1.5, 2.5)
  v.band += (raw - v.band) * (1 - Math.exp(-h / (raw > v.band ? 0.025 : 0.14)))
}

/** The delayed wave history a voice leaves across the lens (`WispWaveTrace`). */
function trace(seeds: number[]) {
  return {
    envelope: 0,
    amplitude: 0,
    amplitudeVelocity: 0,
    glowFast: 0,
    glowSpring: 0,
    glowSpringVelocity: 0,
    glowSlow: 0,
    glow: 0,
    phases: [...seeds],
    // (amplitude, first harmonic) per step, newest at `head - 1`.
    history: new Float32Array(TRACE * 2),
    head: 0,
  }
}
function tickTrace(t: ReturnType<typeof trace>, v: ReturnType<typeof voice>, gate: number, h: number) {
  const follow = (value: number, target: number, rise: number, fall: number) =>
    value + (target - value) * (1 - Math.exp(-h / (target > value ? rise : fall)))
  t.envelope = follow(t.envelope, v.level, 0.022, clamp(0.06 + 0.12 * tuning.phosphor, 0.05, 0.3))
  const w = TAU * clamp(tuning.response, 0.5, 6)
  t.amplitudeVelocity += (-w * w * (t.amplitude - t.envelope) - 2 * 0.52 * w * t.amplitudeVelocity) * h
  t.amplitude += t.amplitudeVelocity * h
  t.glowFast = follow(t.glowFast, v.level, 0.045, 0.13)
  const gw = TAU * 3.6
  t.glowSpringVelocity += (-gw * gw * (t.glowSpring - t.glowFast) - 2 * 0.5 * gw * t.glowSpringVelocity) * h
  t.glowSpring += t.glowSpringVelocity * h
  t.glowSlow = follow(t.glowSlow, v.level, 0.15, 0.7)
  const swell = 0.8 * Math.max(t.glowSpring - 0.22, 0) + 0.05 * Math.max(v.kick, -0.5)
  t.glow = Math.min(Math.max(swell, 0) + 0.42 * t.glowSlow + 0.22 * v.energy, 1.25) * gate
  const go = 0.6 + 1.1 * Math.min(t.envelope * 1.6, 1)
  for (let i = 0; i < 4; i++) t.phases[i] = (t.phases[i] + h * TAU * SPEEDS[i] * go) % TAU
  const emphasis = 0.35 + 0.65 * Math.min(v.band / (v.band + 0.06), 2)
  const amp = Math.max(t.amplitude, 0) * gate
  t.history[t.head * 2] = amp
  t.history[t.head * 2 + 1] = amp * BASE0 * emphasis
  t.head = (t.head + 1) % TRACE
}
/** `tracePast`: lerp between steps `delay / STEP` and the one before. */
function past(t: ReturnType<typeof trace>, delay: number, out: number[]) {
  const d = clamp(delay / STEP, 0, TRACE - 2)
  const i = Math.floor(d)
  const k = d - i
  const a = (t.head + 2 * TRACE - 1 - i) % TRACE
  const b = (a + TRACE - 1) % TRACE
  out[0] = t.history[a * 2] * (1 - k) + t.history[b * 2] * k
  out[1] = t.history[a * 2 + 1] * (1 - k) + t.history[b * 2 + 1] * k
}

// `WispModeMix.gains` and `palette`.
const gains: Record<OrbState, [number, number]> = {
  sleeping: [0.38, 0.08],
  error: [0.16, 0.08],
  connecting: [0.25, 0.25],
  listening: [1.0, 0.35],
  s"#;

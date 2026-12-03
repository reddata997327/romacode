//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/arcade/coin-tuning.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createSignal } from "solid-js"
//   import { createStore, reconcile, unwrap } from "solid-js/store"
//   import { z } from "zod"
//   import type { CoinLight } from "./coin3d"
//   import { layerValues } from "./layers-tuning"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const coinControls_SOURCE: &str = r#"{
  held: {
    title: "Held",
    items: {
      tilt: angle("Rotate X (tilt)", 8),
      turn: angle("Rotate Y (turn)", 0),
      spin: angle("Rotate Z (spin)", 0),
      perspective: { label: "Perspective (× coin size)", min: 1, max: 20, step: 0.5, value: 6, unit: "×" },
      pickup: ms("Pickup rotation", 0, 1000, 220),
    },
  },
  slot: {
    title: "Insert",
    items: {
      tilt: angle("Rotate X (tilt)", 0),
      turn: angle("Rotate Y (turn)", 112),
      spin: angle("Rotate Z (spin)", 0),
      lean: { label: "Lean (screen plane)", min: -30, max: 30, step: 0.5, value: 3.5, unit: "°" },
      align: ms("Line up", 100, 1200, 360),
      slide: ms("Slide in", 100, 1200, 420),
    },
  },
  light: {
    title: "Light",
    items: {
      follow: { label: "Follow the moon beam (1) or manual (0)", min: 0, max: 1, step: 1, value: 1, unit: "" },
      angle: angle("Direction (offset from the beam, or manual)", 0),
      temperature: {
        label: "Colour (cool − / warm +), offset from the beam",
        min: -100,
        max: 100,
        step: 1,
        value: 0,
        unit: "",
      },
      intensity: { label: "Intensity", min: 0, max: 6, step: 0.05, value: 3.2, unit: "" },
      ambient: { label: "Ambient (room reflection)", min: 0, max: 3, step: 0.05, value: 2.4, unit: "" },
      tint: { label: "Metal (silver → brass)", min: 0, max: 1, step: 0.01, value: 0, unit: "" },
      glow: { label: "Glow", min: 0, max: 1, step: 0.01, value: 0, unit: "" },
      rim: ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CoinGroup = String /* keyof Controls */; // original: type CoinGroup = keyof Controls
pub type CoinValues = String; // original interface had only unsupported members
pub fn loadCoinValues() {
    // // Values are saved from Settings, a development tool, so production keeps the defaults, and its
    //   // bundle leaves zod out.
    //   if (import.meta.env.PROD) return
    //   const parsed = z
    //     .record(z.string(), z.record(z.string(), z.number()))
    //     .safeParse(readJson(localStorage.getItem(storageKey)))
    //   if (!parsed.success) return
    //   const next = defaults()
    //   for (const [group, entry] of Object.entries(coinControls) as [CoinGroup, Controls[CoinGroup]][])
    //     for (const [key, item] of Object.entries(entry.items) as [string, Range][]) {
    //       const value = parsed.data[group]?.[key]
    //       if (value !== undefined)
    //         (next[group] as Record<string, number>)[key] = Math.min(item.max, Math.max(item.min, value))
    //     }
    //   setCoinValues(reconcile(next))
}
pub fn setCoinValue(_group: CoinGroup, _key: String, _value: f64) {
    // setCoinValues(group, key as never, value as never)
    //   localStorage.setItem(storageKey, JSON.stringify(unwrap(coinValues)))
}
pub fn resetCoinValues() {
    // setCoinValues(reconcile(defaults()))
    //   localStorage.removeItem(storageKey)
}
pub const coinValuesJson_SOURCE: &str = r#"() => JSON.stringify(unwrap(coinValues), null, 2)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns CoinLight).
pub fn coinLight() {
    // const light = coinValues.light
    //   const follow = light.follow >= 0.5
    //   const temperature =
    //     Math.max(-100, Math.min(100, (follow ? layerValues.beam.temperature : 0) + light.temperature)) / 100
    //   const target = temperature > 0 ? warm : cool
    //   const color = target.map((channel) => 1 + (channel / Math.max(...target) - 1) * Math.abs(temperature)) as [
    //     number,
    //     number,
    //     number,
    //   ]
    //   // The beam travels this way across the image
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The token's poses and the coin → screen timings, in one place (Settings › 404 arcade › Coin):
 * how it turns when picked up, how it lines up with the slot, and the fade to black and back.
 * Values persist in localStorage; "Copy values" exports them as JSON to bake in here as defaults.
 */

type Range = { label: string; min: number; max: number; step: number; value: number; unit: string }
const angle = (label: string, value: number): Range => ({ label, min: -180, max: 180, step: 1, value, unit: "°" })
const ms = (label: string, min: number, max: number, value: number): Range => ({
  label,
  min,
  max,
  step: 10,
  value,
  unit: "ms",
})

type Controls = typeof coinControls
const defaults = () =>
  Object.fromEntries(
    Object.entries(coinControls).map(([group, entry]) => [
      group,
      Object.fromEntries(Object.entries(entry.items).map(([key, item]) => [key, item.value])),
    ]),
  ) as CoinValues

const storageKey = "romacode-arcade-coin-v1"

export const [coinValues, setCoinValues] = createStore<CoinValues>(defaults())
/** Settings › Coin › Preview: the token held still over the cabinet, in its held pose. */
export const [coinPreview, setCoinPreview] = createSignal(false)
/** Bumped by Settings › Coin › Replay insert. */
export const [coinReplay, setCoinReplay] = createSignal(0)

/** Saved values over the defaults, each kept inside its control's range. */






function readJson(text: string | null) {
  if (!text) return undefined
  try {
    return JSON.parse(text) as unknown
  } catch {
    return undefined
  }
}

// The painted beam's own direction in the room still (public/arcade404/layers/layers.json
// beam.angle: degrees, image y down), and the beam colour ramps layers-gl.ts uses.
const beamAngle = 132.72
const warm = [1, 0.71, 0.42]
const cool = [0.42, 0.66, 1]

/** The coin's light from the Coin › Light values: by default the moon beam's direction and colour. */
 the light comes from the opposite side, a little
  // behind the coin (y up in the coin's scene).
  const degrees = (follow ? beamAngle + layerValues.beam.angle : 90) + light.angle
  const radians = (degrees * Math.PI) / 180
  return {
    color,
    intensity: light.intensity * (follow ? Math.min(1.5, layerValues.beam.intensity / 1.71) : 1),
    // A little in front of the coin, so its face reads; the beam itself comes from behind the cabinet.
    direction: [-Math.cos(radians), Math.sin(radians), 0.25],
    ambient: light.ambient,
    tint: light.tint,
    glow: light.glow,
    rim: light.rim,
  }
}"#;

//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/arcade3d/tuning.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createEffect, createSignal } from "solid-js"
//   import { createStore, reconcile, unwrap } from "solid-js/store"
//   import { z } from "zod"
//   import { setSiteSetting, siteSettings } from "../settings"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const controls_SOURCE: &str = r#"{
  moon: {
    title: "Moonlight",
    items: {
      intensity: range("Shaft brightness", 0, 3, 0.01, 0.9),
      density: range("Shaft density", 0, 3, 0.01, 0.89),
      width: range("Beam width", 0.4, 2.5, 0.01, 1.52),
      softness: range("Beam softness", 0, 1, 0.01, 0.5),
      azimuth: range("Direction (azimuth)", -60, 60, 0.5, 0, "°"),
      elevation: range("Direction (elevation)", -30, 30, 0.5, 1, "°"),
      pool: range("Floor pool", 0, 3, 0.01, 1.16),
      key: range("Light on cabinet", 0, 4, 0.01, 1),
      hue: range("Hue", 0, 360, 1, 197, "°"),
      saturation: range("Saturation", 0, 1, 0.01, 0.45),
      clouds: range("Cloud flicker", 0, 1, 0.01, 0.25),
    },
  },
  glow: {
    title: "Machine glow (cabinet light on the room)",
    items: {
      intensity: range("Intensity", 0, 4, 0.01, 1),
      radius: range("Radius", 0.3, 6, 0.05, 2.2, " m"),
      falloff: range("Falloff", 0.5, 4, 0.05, 2),
      hue: range("Hue", 0, 360, 1, 221, "°"),
      saturation: range("Saturation", 0, 1, 0.01, 0.82),
    },
  },
  screen: {
    title: "Screen light spill",
    items: {
      intensity: range("Intensity", 0, 4, 0.01, 1),
      radius: range("Radius", 0.3, 6, 0.05, 3.2, " m"),
      hue: range("Hue", 0, 360, 1, 221, "°"),
      saturation: range("Saturation", 0, 1, 0.01, 0.76),
    },
  },
  edges: {
    title: "Edge strips and marquee light",
    items: {
      intensity: range("Intensity", 0, 4, 0.01, 1),
      hue: range("Hue", 0, 360, 1, 213, "°"),
      sat ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Group = String /* keyof typeof controls */; // original: type Group = keyof typeof controls
pub const qualities: Vec<&str> = vec!["auto", "high", "medium", "low"];
pub type QualitySetting = String /* (typeof qualities)[number] */; // original: type QualitySetting = (typeof qualities)[number]
pub fn applyTuning(_input: String) {
    // const schema = z
    //     .object({
    //       ...Object.fromEntries(
    //         Object.entries(controls).map(([group, section]) => [
    //           group,
    //           z
    //             .object(
    //               Object.fromEntries(
    //                 Object.entries(section.items).map(([key, item]) => [key, z.number().min(item.min).max(item.max)]),
    //               ),
    //             )
    //             .partial(),
    //         ]),
    //       ),
    //       quality: z.enum(qualities),
    //     })
    //     .partial()
    //   const parsed = schema.safeParse(input)
    //   if (!parsed.success) return false
    //   const next = defaults()
    //   const data = parsed.data as Partial<Record<string, unknown>>
    //   for (const group of Object.keys(controls) as Group[]) Object.assign(next[group], data[group] ?? {})
    //   if (parsed.data.quality) next.quality = parsed.data.quality
    //   setTuning(reconcile(next))
    //   return true
}
pub fn followTuning() {
    // // Production always renders the default settings, so there is nothing to follow, and its bundle
    //   // leaves zod out.
    //   if (import.meta.env.PROD) return
    //   createEffect(() => {
    //     if (!applyTuning(siteSettings.arcade3d)) setTuning(reconcile(defaults()))
    //   })
}
pub fn setTuningValue(_group: Group, _key: String, _value: f64) {
    // setSiteSetting("arcade3d", { ...unwrap(tuning), [group]: { ...unwrap(tuning)[group], [key]: value } })
}
pub fn setQualitySetting(_value: QualitySetting) {
    // setSiteSetting("arcade3d", { ...unwrap(tuning), quality: value })
}
pub fn resetTuning() {
    // setSiteSetting("arcade3d", {})
}
pub const hsv_SOURCE: &str = r#"(hue: number, saturation: number): [number, number, number] => {
  const f = (n: number) => {
    const k = (n + hue / 60) % 6
    return 1 - saturation * Math.max(0, Math.min(k, 4 - k, 1))
  }
  return [f(5), f(3), f(1)]
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const swatch_SOURCE: &str = r#"(hue: number, saturation: number) =>
  `rgb(${hsv(hue, saturation)
    .map((channel) => Math.round(channel * 255))
    .join(" ")})`"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Live settings for the three.js arcade, shown in the site's Settings panel ("404 arcade", ⇧S or the
 * gear). Each control has a range and a default; the defaults are the tuned look. Values persist in
 * the site's settings and apply every frame.
 */

type Range = { label: string; min: number; max: number; step: number; value: number; unit?: string }
const range = (label: string, min: number, max: number, step: number, value: number, unit?: string): Range => ({
  label,
  min,
  max,
  step,
  value,
  unit,
})

type Values = { [G in Group]: { [K in keyof (typeof controls)[G]["items"]]: number } } & { quality: QualitySetting }

const defaults = () =>
  Object.fromEntries([
    ...Object.entries(controls).map(([group, section]) => [
      group,
      Object.fromEntries(Object.entries(section.items).map(([key, item]) => [key, item.value])),
    ]),
    ["quality", "auto"],
  ]) as Values

const [tuning, setTuning] = createStore<Values>(defaults())
export { tuning }
const [fps, setFps] = createSignal(0)
export { fps, setFps }

/** Merge saved values over the defaults; anything missing or out of range falls back. */


/**
 * The values live in the site's settings (`arcade3d`), so they persist, export and import with
 * the rest; this follows that setting, including Reset and Import from the Settings panel.
 */








/** Hue (degrees) and saturation (0–1) at full value, as sRGB channels (0–1). No three.js here: this
 * module loads with the page, before three.js. */
/** The same colour as CSS, for the swatches. */"#;

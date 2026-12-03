//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/core/color/style.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { RGBA } from "@opentui/core"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type DiagramRgb = String /* readonly [number, number, number] */; // original: type DiagramRgb = readonly [number, number, number]
pub type DiagramFadeStep = String /* 1 | 2 | 3 | 4 | 5 */; // original: type DiagramFadeStep = 1 | 2 | 3 | 4 | 5
pub const DIAGRAM_FADE_STEPS: Vec<f64> = vec![1, 2, 3, 4, 5];
// Original TypeScript signature (returns Array<`$).
pub fn numberedStyleKeys(_prefix: Prefix, _steps: Vec<String /* readonly Step */>) {
    // Prefix
}
// Original TypeScript signature (returns RGBA).
pub fn rgba(_rgb: DiagramRgb) {
    // return RGBA.fromInts(rgb[0], rgb[1], rgb[2], 255)
}
// Original TypeScript signature (returns RGBA
export function blendColor(from: RGBA | undefined, to: RGBA | undefined, amount: number): RGBA | undefined
export function blendColor(from: RGBA | undefined, to: RGBA | undefined, amount: number): RGBA | undefined).
pub fn blendColor(_from: RGBA, _to: RGBA, _amount: f64) {
    // if (!from && !to) return undefined
    //   if (!from) return to
    //   if (!to) return from
    //
    //   const [fromR, fromG, fromB, fromA] = from.toInts()
    //   const [toR, toG, toB, toA] = to.toInts()
    //   const mix = (left: number, right: number) => left + (right - left) * amount
    //
    //   return RGBA.fromInts(mix(fromR, toR), mix(fromG, toG), mix(fromB, toB), mix(fromA, toA))
}
// Original TypeScript signature (returns RGBA | undefined
export function blendColor(from: RGBA | undefined, to: RGBA | undefined, amount: number): RGBA | undefined).
pub fn blendColor(_from: RGBA, _to: RGBA, _amount: f64) {
    // if (!from && !to) return undefined
    //   if (!from) return to
    //   if (!to) return from
    //
    //   const [fromR, fromG, fromB, fromA] = from.toInts()
    //   const [toR, toG, toB, toA] = to.toInts()
    //   const mix = (left: number, right: number) => left + (right - left) * amount
    //
    //   return RGBA.fromInts(mix(fromR, toR), mix(fromG, toG), mix(fromB, toB), mix(fromA, toA))
}
// Original TypeScript signature (returns RGBA | undefined).
pub fn blendColor(_from: RGBA, _to: RGBA, _amount: f64) {
    // if (!from && !to) return undefined
    //   if (!from) return to
    //   if (!to) return from
    //
    //   const [fromR, fromG, fromB, fromA] = from.toInts()
    //   const [toR, toG, toB, toA] = to.toInts()
    //   const mix = (left: number, right: number) => left + (right - left) * amount
    //
    //   return RGBA.fromInts(mix(fromR, toR), mix(fromG, toG), mix(fromB, toB), mix(fromA, toA))
}
// Original TypeScript signature (returns boolean).
pub fn colorsEqual(_left: RGBA, _right: RGBA) {
    // if (!left || !right) return left === right
    //   return left.equals(right)
}
// Original TypeScript signature (returns Record<Style, RGBA>
export function createColorRampTheme<Style extends string>(
  styles: readonly Style[],
  from: RGBA | undefined,
  to: RGBA | undefined,
): Record<Style, RGBA | undefined>
export function createColorRampTheme<Style extends string>(
  styles: readonly Style[],
  from: RGBA | undefined,
  to: RGBA | undefined,
): Record<Style, RGBA | undefined>).
pub fn createColorRampTheme(_styles: Vec<String /* readonly Style */>, _from: RGBA, _to: RGBA) {
    // return Object.fromEntries(
    //     styles.map((style, index) => [style, blendColor(from, to, (index + 1) / (styles.length + 1))]),
    //   ) as Record<Style, RGBA | undefined>
}
// Original TypeScript signature (returns Record<Style, RGBA | undefined>
export function createColorRampTheme<Style extends string>(
  styles: readonly Style[],
  from: RGBA | undefined,
  to: RGBA | undefined,
): Record<Style, RGBA | undefined>).
pub fn createColorRampTheme(_styles: Vec<String /* readonly Style */>, _from: RGBA, _to: RGBA) {
    // return Object.fromEntries(
    //     styles.map((style, index) => [style, blendColor(from, to, (index + 1) / (styles.length + 1))]),
    //   ) as Record<Style, RGBA | undefined>
}
// Original TypeScript signature (returns Record<Style, RGBA | undefined>).
pub fn createColorRampTheme(_styles: Vec<String /* readonly Style */>, _from: RGBA, _to: RGBA) {
    // return Object.fromEntries(
    //     styles.map((style, index) => [style, blendColor(from, to, (index + 1) / (styles.length + 1))]),
    //   ) as Record<Style, RGBA | undefined>
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"${Step}`> {
  return steps.map((step) => `${prefix}${step}` as `${Prefix}${Step}`)
}"#;

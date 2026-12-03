//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/arcade/arcade.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { useI18n } from "~/context/i18n"
//   import "./arcade.css"
//   import { createEffect, createSignal, lazy, on, onCleanup, onMount, Show } from "solid-js"
//   import { siteSettings } from "../settings"
//   import { createCamera, fit, toScreen, toWorld, type View, type Viewport } from "./camera"
//   import type { Game } from "./games"
//   import {
//   import { ArcadeChrome, arcadeMenu } from "./chrome"
//   import type { CoinLayer } from "./coin3d"
//   import { dropOutcome, escapeAction, powerDownDuration, type ArcadeMoment } from "./flow"
//   import { sendKey } from "./games"
//   import { ArcadeLayers } from "./layers"
//   import { ArcadePanel } from "./panel"
//   import { isPhone } from "./phone"
//   import { ArcadeScreen, mobileCopy, type ScreenState } from "./screen"
//   import { homography, unitPoint } from "./homography"
//   import { coinLight, coinPreview, coinReplay, coinValues, loadCoinValues } from "./coin-tuning"
//   import { layerValues } from "./layers-tuning"
//   import { duckAmbience, play, startAudio, unlockAudio } from "./sound"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn Arcade404(_props: String /* { mode?: "image" | "hybrid" | "layers" } */) {
    // const i18n = useI18n()
    //   // "layers" is the hybrid with the room split into layers and its light drawn live (layers.tsx).
    //   const hybrid = props.mode === "hybrid" || props.mode === "layers"
    //   // Where the token goes in and how big it is: the hybrid's slot is the room shot's, seen close up.
    //   const slot = hybrid ? slotSlit : slit
    //   const tokenSize = hybrid ? slotCoinSize : coinSize
    //   const [phase, setPhase] = createSignal<ArcadeMoment>("floor")
    //   const [screenState, setScreenState] = createSignal<ScreenState>("404")
    //   const [game, setGame] = createSignal<Game>()
    //   const [gpu, setGpu] = createSignal<boolean>()
    //   const [frame, setFrame] = createSignal<HTMLIFrameElement>()
    //   const [live, setLive] = createSignal(false)
    //   const [reduced, setReduced] = createSignal(false)
    //   const [touch, setTouch] = createSignal(false)
    //   const [portrait, setPortrait] = createSignal(false)
    //   const [frontReady, setFrontReady] = createSignal(false)
    //   const [layout, setLayout] = createSignal(0.8)
    //   const [announce, setAnnounce] = createSignal("")
    //   const [poweringDown, setPoweringDown] = createSignal(false)
    //   const [coin3d, setCoin3d] = createSignal(false)
    //   // Phones (phone.ts): the still only. No three.js, no cabinet plate; the coin goes in on the room
    //   // shot and the screen there powers on with a message instead of the games.
    //   const [phone, setPhone] = createSignal(false)
    //   // ?debug=screen: the traced glass opening outlined over the painting (screen-mask.json).
    //   const [debugScreen, setDebugScreen] = createSignal(false)
    //
    //   let stage: HTMLDivElement | undefined
    //   let sceneImage: HTMLElement | undefined
    //   let closeup: HTMLImageElement | undefined
    //   let frontImage: HTMLImageElement | undefined
    //   let plate: HTMLImageElement | undefined
    //   let screenElement: HTMLDivElement | undefined
    //   let coinElement: HTMLButtonElement | undefined
    //   let coinCanvas: HTMLCanvasElement | undefined
    //   let coinLayer: CoinLayer | undefined
    //   let coinLoading = false
    //   let disposed = false
    //   let slotGlow: HTMLDivElement | undefined
    //   // The hybrid's token going into the slit: only what is inside the slit stays visible.
    //   let sinking = false
    //   // The hybrid's screen: painted on the cabinet in the room shot, or straight on in the select
    //   // framing (the cabinet plate). It switches while the stage is black (credit, powerDown).
    //   let facing = false
    //   // The black over the stage for the fades.
    //   let fade: HTMLDivElement | undefined
    //
    //   const viewport: Viewport = { width: 1440, height: 900 }
    //   const camera = createCamera({ x: scene.x + scene.w / 2, y: scene.y + scene.h / 2, scale: 1440 / scene.w })
    //   const coin: Coin = {
    //     at: { ...coinHome },
    //     lift: 1,
    //     tiltX: 74,
    //     turnY: 0,
    //     spin: -18,
    //     roll: 0,
    //     layer: "front",
    //     dim: 0,
    //     visible: true,
    //   }
    //   let coinShown = true
    // // ... (truncated 129 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The coin's pose: where it is (world units), how it is turned (degrees) and which layer it is on.
type Coin = {
  at: Point
  /** Extra size while held, as if lifted toward the camera. */
  lift: number
  tiltX: number
  turnY: number
  spin: number
  /** Lean in the screen plane, degrees: lines the edge-on token up with the slit. */
  roll: number
  /** "behind" slides it under the slot faceplate. */
  layer: "front" | "behind"
  dim: number
  visible: boolean
}

const sceneSources = [960, 1600, 2752]
// How much larger than life a phone draws the token, so a finger can find it.
const phoneCoin = 2.4
// The image version's Settings rows, loaded with the panel (development only, like Settings).
const ImageSettings = import.meta.env.DEV
  ? lazy(() => import("./settings").then((module) => ({ default: module.ImageArcadeSettings })))
  : () => undefined
// Mode "layers" adds its light and dust rows (404 arcade › Layers).
const LayersSettings = import.meta.env.DEV ? lazy(() => import("./layers-settings")) : () => undefined
// The token's poses and the fade timings (404 arcade › Coin).
const CoinSettings = import.meta.env.DEV ? lazy(() => import("./coin-settings")) : () => undefined
// three.js is browser-only: in the server build this is undefined, so the coin's WebGL module never
// enters the Worker's bundle (its module start-up breaks the Worker; test/server-bundle.test.ts).
const loadCoin3d = import.meta.env.SSR ? undefined : () => import("./coin3d")
// A framing zoomed in by `factor` about its centre (Settings › Door zoom, Screen zoom).
const zoomed = (rect: Rect, factor: number): Rect => ({
  x: rect.x + (rect.w - rect.w / factor) / 2,
  y: rect.y + (rect.h - rect.h / factor) / 2,
  w: rect.w / factor,
  h: rect.h / factor,
})
// The hybrid's slot lamp glow, around its slit (world units).
const slotGlowRect: Rect = { x: slotSlit.x - 220, y: slotSlit.y - 220, w: 440, h: 440 }
// The room's painted opening (screen-mask.json) in the screen's own box: through the inverse of the
// box → painted-quad mapping, so the clip lands on the painting exactly, whatever the camera does.
const roomOutline = roomMask.map((point) => unitPoint(sceneGlass, point)).map(({ x, y }) => [x * 100, y * 100])
const plateOutline = plateMask.map(([x, y]) => [((x - glass.x) / glass.w) * 100, ((y - glass.y) / glass.h) * 100])
const percent = (points: number[][]) =>
  `polygon(${points.map(([x, y]) => `${x.toFixed(3)}% ${y.toFixed(3)}%`).join(", ")})`
const roomClip = percent(roomOutline)
// The same outlines as SVG paths in a 100 × 100 box, for the lip's shadow and the debug outline.
const outlinePath = (points: number[][]) => `M${points.map(([x, y]) => `${x.toFixed(3)} ${y.toFixed(3)}`).join("L")}Z`
const roomPath = outlinePath(roomOutline)
const platePath = outlinePath(plateOutline)
// Before hydration the room shot covers the stage (layers.css; portrait screens centre the cabinet) with an empty painted glass:
// this runs as the page is parsed and pins the server-rendered screen ("404 / INSERT COIN") onto it
// with the same mapping the live page uses, so the first paint already shows the screen, in the
// same place and size as once the page is live (no empty flash, no jump).
const firstPaintScript = `(() => {
  const screen = document.currentScript.previousElementSibling
  const stage = screen && screen.closest('[data-slot="stage"]')
  if (!stage) return
  const quad = ${JSON.stringify(sceneGlass.map((point) => [point.x, point.y]))}
  const width = stage.clientWidth, height = stage.clientHeight
  const phone = matchMedia("(hover: none) and (pointer: coarse)").matches && Math.min(innerWidth, innerHeight) < 600
  const frame = height > width * 1.1 ? ${JSON.stringify(framing.sceneTall)} : phone ? ${JSON.stringify(framing.sceneCentred)} : ${JSON.stringify(scene)}
  const scale = Math.max(width / frame.w, height / frame.h)
  const cx = frame.x + frame.w / 2, cy = frame.y + frame.h / 2
  const [p0, p1, p2, p3] = quad.map(([x, y]) => [(x - cx) * scale + width / 2, (y - cy) * scale + height / 2])
  Object.assign(screen.style, { display: "block", position: "absolute", left: "0", top: "0", zIndex: "5", transformOrigin: "0 0", clipPath: ${JSON.stringify(roomClip)} })
  const w = screen.offsetWidth, h = screen.offsetHeight
  const dx1 = p1[0] - p2[0], dx2 = p3[0] - p2[0], dx3 = p0[0] - p1[0] + p2[0] - p3[0]
  const dy1 = p1[1] - p2[1], dy2 = p3[1] - p2[1], dy3 = p0[1] - p1[1] + p2[1] - p3[1]
  const den = dx1 * dy2 - dx2 * dy1 || 1e-9
  const g = (dx3 * dy2 - dx2 * dy3) / den, k = (dx1 * dy3 - dx3 * dy1) / den
  const a = p1[0] - p0[0] + g * p1[0], b = p3[0] - p0[0] + k * p3[0]
  const d = p1[1] - p0[1] + g * p1[1], e = p3[1] - p0[1] + k * p3[1]
  screen.style.transform = "matrix3d(" + [a / w, d / w, 0, g / w, b / h, e / h, 0, k / h, 0, 0, 1, 0, p0[0], p0[1], 0, 1].join(",") + ")"
})()`
const srcset = (name: string, widths: number[], type: string) =>
  widths.map((width) => `/arcade404/${name}-${width}.${type} ${width}w`).join(", ")

const smooth = (edge0: number, edge1: number, value: number) => {
  const t = Math.min(1, Math.max(0, (value - edge0) / (edge1 - edge0)))
  return t * t * (3 - 2 * t)
}
const mix = (a: number, b: number, t: number) => a + (b - a) * t
// The fades to and from black (CSS easing): in slowly, out gently.
const easeIn = "cubic-bezier(0.55, 0, 1, 0.45)"
const easeOut = "cubic-bezier(0.22, 1, 0.36, 1)"
const inside = (rect: Rect, point: Point) =>
  point.x >= rect.x && point.x <= rect.x + rect.w && point.y >= rect.y && point.y <= rect.y + rect.h

/**
 * The 404 page's arcade: a token on the floor of an abandoned arcade. Drag it onto the cabinet to
 * zoom to the coin door, drop it into the slot, and the camera climbs to the screen, where the
 * Anomaly Arcade games are one press away. Every layer lives in one world space (geometry.ts),
 * and a spring camera moves over it.
 *
 * The "hybrid" mode keeps the stills but draws the token with three.js (coin3d.ts) and pins the
 * code-drawn screen onto th"#;

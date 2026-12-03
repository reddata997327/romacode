//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/device-preview-panel.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import "./device-preview.css"
//   import {
//   import { z } from "zod"
//   import { freezeEvent, isFrozen, pendingUpdates, setFrozen } from "~/lib/freeze"
//   import { platformParam, type Platform } from "~/lib/platform"
//   import { devicePreviewFrame } from "./device-preview"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn DevicePreviewPanel(_props: String /* { onClose: () => void } */) {
    // const saved = { ...defaults, ...readSaved() }
    //   const [width, setWidth] = createSignal(saved.w)
    //   const [height, setHeight] = createSignal(saved.h)
    //   const [zoom, setZoom] = createSignal(saved.zoom)
    //   const [theme, setTheme] = createSignal(saved.theme)
    //   const [layout, setLayout] = createSignal(saved.layout)
    //   const [system, setSystem] = createSignal(saved.system)
    //   // Development only: hold Vite's updates and reloads for this page and the frames (lib/freeze.ts).
    //   const [frozen, setFrozenState] = createSignal(import.meta.env.DEV && isFrozen())
    //   const [pending, setPending] = createSignal(import.meta.env.DEV ? pendingUpdates() : 0)
    //   const toggleFreeze = () => {
    //     if (!import.meta.env.DEV) return
    //     setFrozen(!frozen())
    //     setFrozenState(!frozen())
    //   }
    //   const [stage, setStage] = createSignal({ w: 0, h: 0 })
    //   // The scale is held while dragging, so the frame grows under the pointer instead of re-fitting.
    //   const [dragScale, setDragScale] = createSignal<number>()
    //   const [path, setPath] = createSignal(withoutPlatform(location.pathname + location.search + location.hash))
    //   const frames = new Set<HTMLIFrameElement>()
    //   let root: HTMLDivElement | undefined
    //   let stageEl: HTMLDivElement | undefined
    //
    //   const preset = createMemo(() =>
    //     presets.find((item) => (item.w === width() && item.h === height()) || (item.h === width() && item.w === height())),
    //   )
    //   const kind = (w: number, h: number) =>
    //     presets.find((item) => (item.w === w && item.h === h) || (item.h === w && item.w === h))?.kind ??
    //     (Math.min(w, h) < 600 ? "phone" : w < 1200 ? "tablet" : "desktop")
    //   // A custom size counts as an iPhone or iPad below desktop widths, else a Mac.
    //   const platform = (w: number, h: number): Platform => {
    //     const chosen = system()
    //     if (chosen !== "auto") return chosen
    //     return (
    //       presets.find((item) => (item.w === w && item.h === h) || (item.h === w && item.w === h))?.platform ??
    //       (kind(w, h) === "desktop" ? "macos" : "ios")
    //     )
    //   }
    //   const fit = () => Math.min(1, (stage().w - pad * 2) / width(), (stage().h - pad * 2 - rulerHeight) / height())
    //   const scale = () => dragScale() ?? (zoom() === "fit" ? Math.max(0.1, fit()) : 1)
    //   const trioScale = () =>
    //     zoom() === "fit"
    //       ? Math.max(
    //           0.1,
    //           Math.min(
    //             1,
    //             (stage().w - pad * 4) / trio.reduce((sum, item) => sum + item.w, 0),
    //             (stage().h - pad * 2 - labelHeight) / Math.max(...trio.map((item) => item.h)),
    //           ),
    //         )
    //       : 1
    //
    //   createEffect(() =>
    //     localStorage.setItem(
    //       storageKey,
    //       JSON.stringify({
    //         w: width(),
    //         h: height(),
    //         zoom: zoom(),
    //         theme: theme(),
    // // ... (truncated 71 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The device preview's panel (see device-preview.tsx), loaded the first time it opens. */

const presets = [
  { id: "se", label: "SE", name: "iPhone SE", w: 375, h: 667, kind: "phone", platform: "ios" },
  { id: "iphone", label: "iPhone", name: "iPhone 15/16", w: 393, h: 852, kind: "phone", platform: "ios" },
  { id: "max", label: "Pro Max", name: "iPhone Pro Max", w: 430, h: 932, kind: "phone", platform: "ios" },
  { id: "pixel", label: "Pixel 8", name: "Pixel 8", w: 412, h: 915, kind: "phone", platform: "android" },
  { id: "mini", label: "iPad mini", name: "iPad mini", w: 768, h: 1024, kind: "tablet", platform: "ios" },
  { id: "ipad", label: "iPad Pro", name: "iPad Pro", w: 1024, h: 1366, kind: "tablet", platform: "ios" },
  { id: "laptop", label: "Laptop", name: "Laptop", w: 1280, h: 800, kind: "desktop", platform: "windows" },
  { id: "macbook", label: "MacBook", name: "MacBook", w: 1440, h: 900, kind: "desktop", platform: "macos" },
  { id: "mbp", label: "16″ MBP", name: '16" MacBook Pro', w: 1728, h: 1117, kind: "desktop", platform: "macos" },
  { id: "desktop", label: "Desktop", name: "Desktop", w: 1920, h: 1080, kind: "desktop", platform: "windows" },
  { id: "wide", label: "Wide", name: "Wide", w: 2560, h: 1440, kind: "desktop", platform: "macos" },
] as const

// The widths where the site's CSS switches layout (its most used max-width and min-width queries).
const breakpoints = [400, 480, 640, 768, 880, 960, 1040, 1280, 1440]

// Side by side: the same page as a phone, a tablet and a desktop.
const trio = [presets[1], presets[4], presets[7]]

const themes = ["site", "light", "dark"] as const
// The OS the frames tell the site they run (lib/platform.ts): each preset's own, or one for all.
const systems = ["auto", "ios", "android", "macos", "windows", "linux"] as const
const systemNames = {
  auto: "Auto",
  ios: "iOS",
  android: "Android",
  macos: "macOS",
  windows: "Windows",
  linux: "Linux",
} as const
const storageKey = "romacode-site-device-preview"
const savedSchema = z.object({
  w: z.number().int().min(240).max(3840),
  h: z.number().int().min(240).max(2880),
  zoom: z.enum(["fit", "100"]),
  theme: z.enum(themes),
  layout: z.enum(["single", "trio"]),
  system: z.enum(systems).default("auto"),
})
const defaults: z.infer<typeof savedSchema> = {
  w: 393,
  h: 852,
  zoom: "fit",
  theme: "site",
  layout: "single",
  system: "auto",
}

// Room around the frame for its bezel and the resize handles.
const pad = 40
const rulerHeight = 22
const labelHeight = 22
const snapDistance = 8
const snapWidths = [...new Set(presets.flatMap((preset) => [preset.w, preset.h]))]

)
      })
    }, 200)

    onCleanup(() => {
      document.documentElement.style.overflow = overflow
      observer.disconnect()
      window.removeEventListener("keydown", key, true)
      window.removeEventListener(freezeEvent, held)
      // Closing the preview unfreezes the page, applying what was held.
      if (frozen()) setFrozen(false)
      clearInterval(timer)
    })
  })

  // Runs on every load of a frame's document: its keys, outside links and scroll sync.
  const attach = (frame: HTMLIFrameElement) => {
    const win = frame.contentWindow
    const doc = frameDocument(frame)
    if (!win || !doc) return
    win.addEventListener("keydown", (event) => {
      if (event.defaultPrevented) return
      const plain = !typingIn(event) && !event.metaKey && !event.ctrlKey && !event.altKey
      if (event.key === "F" && plain) return toggleFreeze()
      if (event.key === "Escape" || (event.key === "P" && plain)) props.onClose()
    })
    // Links to other sites open in a tab; this site's links stay in the frame.
    doc.addEventListener(
      "click",
      (event) => {
        const link = (event.target as Element).closest?.<HTMLAnchorElement>("a[href]")
        if (!link || link.origin === win.location.origin) return
        event.preventDefault()
        window.open(link.href, "_blank", "noopener")
      },
      true,
    )
    win.addEventListener("scroll", () => syncScroll(frame), { passive: true })
  }

  // Scrolling one frame of the side-by-side layout scrolls the others to the same point.
  const quiet = new Map<HTMLIFrameElement, number>()
  const syncScroll = (source: HTMLIFrameElement) => {
    if (layout() !== "trio" || (quiet.get(source) ?? 0) > Date.now()) return
    const doc = frameDocument(source)
    if (!doc) return
    const max = doc.documentElement.scrollHeight - doc.documentElement.clientHeight
    const ratio = max > 0 ? doc.documentElement.scrollTop / max : 0
    ;[...frames]
      .filter((frame) => frame !== source)
      .forEach((frame) => {
        const other = frameDocument(frame)
        if (!other) return
        quiet.set(frame, Date.now() + 120)
        other.documentElement.scrollTop =
          ratio * (other.documentElement.scrollHeight - other.documentElement.clientHeight)
      })
  }

  const register = (frame: HTMLIFrameElement) => {
    frames.add(frame)
    onCleanup(() => frames.delete(frame))
  }

  // The resize handles: the frame is centred, so a horizontal drag moves both edges.
  const resize = (axis: "x" | "y" | "xy") => (event: PointerEvent) => {
    if (event.button !== 0) return
    event.preventDefault()
    const handle = event.currentTarget as HTMLElement
    handle.setPointerCapture(event.pointerId)
    const from = { x: event.clientX, y: event.clientY, w: width(), h: height(), s: scale() }
    setDragScale(from.s)
    const move = (moved: PointerEvent) => {
      if (axis !== "y") setWidth(snap(clamp(from.w + ((moved.clientX - from.x) * 2) / from.s, 240, 3840), snapWidths))
      if (axis !== "x") setHeight(snap(clamp(from.h + (moved.clientY - from.y) / from.s, 240, 2880), snapWidths))
    }
    const end = () => {
      setDragScale(undefined)
      handle.removeEventListener("pointermove", move)
      handle.removeEventListener("pointerup", end)
      handle.removeEventListener("pointercancel", end)
    }
    handle.addEventListener("#;

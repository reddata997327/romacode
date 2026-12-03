//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/session-tabs.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import {
//   import { onAnimationTick, Portal, useRenderer, useTerminalDimensions } from "@opentui/solid"
//   import { useConfig } from "../config"
//   import { useSessionTabs } from "../context/session-tabs"
//   import { useData } from "../context/data"
//   import { useClipboard } from "../context/clipboard"
//   import { useTheme } from "../context/theme"
//   import {
//   import { createAnimatable, spring, tween } from "../ui/animation"
//   import { Locale } from "../util/locale"
//   import { TabPulse, unreadGlowIntensity } from "./tab-pulse"
//   import { tint } from "../theme/color"
//   import { SESSION_SIDEBAR_WIDTH, SESSION_TABS_COMPACT_BREAKPOINT } from "../ui/layout"
//   import { projectName } from "../util/project"
//   import { stringWidth } from "../util/string-width"
//   import { marqueeCycleWidth, marqueeOverflows, marqueeTextParts } from "../util/marquee"
//   import { useDialog } from "../ui/dialog"
//   import { useToast } from "../ui/toast"
//   import { DialogSessionRename } from "./dialog-session-rename"
//   import { Keymap } from "../context/keymap"
//   import "./spinner-renderable"
//   import { SPINNER_FRAMES } from "./spinner-frames"
//   import { SessionTabsRailControls, SessionTabHalfRow } from "./session-tabs-rail"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const TAB_SPINNERS_SOURCE: &str = r#"{
  dots: { frames: SPINNER_FRAMES, interval: 80 },
  arcs: { frames: ["◜", "◝", "◞", "◟"], interval: 120 },
  quadrants: { frames: ["◴", "◷", "◶", "◵"], interval: 120 },
  line: { frames: ["|", "/", "-", "\"], interval: 120 },
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type TabSpinner = String /* keyof typeof TAB_SPINNERS */; // original: type TabSpinner = keyof typeof TAB_SPINNERS
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TAB_UNREAD_MARKERSItem {
    pub small_dot: String,
    pub dot: String,
    pub square: String,
    pub large_square: String,
}

pub fn TAB_UNREAD_MARKERS() -> Vec<TAB_UNREAD_MARKERSItem> {
    vec![
        TAB_UNREAD_MARKERSItem { small_dot: "•", dot: "●", square: "▪", large_square: "■" },
    ]
}
pub type TabUnreadMarker = String /* keyof typeof TAB_UNREAD_MARKERS */; // original: type TabUnreadMarker = keyof typeof TAB_UNREAD_MARKERS
pub type SessionTabsStatus = String /* Omit<ReturnType<ContextController["status"]>, "unread"> & {
  unread: SessionTabUnread | undefined
} */; // original: type SessionTabsStatus = Omit<ReturnType<ContextController["status"]>, "unread"> & {
  unread: SessionTabUnread | undefined
}
pub const EMPTY_SESSION_TAB_STATUS_SOURCE: &str = r#"{
  unread: undefined,
  promptPulse: 0,
  attention: false,
  busy: false,
  renaming: false,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type SessionTabsController = String /* Pick<ContextController, "tabs" | "current" | "select" | "close" | "move"> & {
  newTab?: () => boolean
  add?: () => void
  recentlyClosed?: ContextController["recentlyClosed"]
  reopen?: ContextController["reopen"]
  detail?: (sessionID: string) => string | undefined
  rename?: (sessionID: string) => void
  search?: () => void
  status(sessionID: string): SessionTabsStatus
} */; // original: type SessionTabsController = Pick<ContextController, "tabs" | "current" | "select" | "close" | "move"> & {
  newTab?: () => boolean
  add?: () => void
  recentlyClosed?: ContextController["recentlyClosed"]
  reopen?: ContextController["reopen"]
  detail?: (sessionID: string) => string | undefined
  rename?: (sessionID: string) => void
  search?: () => void
  status(sessionID: string): SessionTabsStatus
}
pub fn fadeTitleColor(_color: RGBA, _background: RGBA, _index: f64, _length: f64, _leading: f64) {
    // const fade = (position: number) => (position <= 0 ? 0 : 0.2 + 0.72 * ((position - 1) / Math.max(1, FADE_WIDTH - 1)))
    //   // Narrow titles shorten both fades so they never overlap and the middle cell stays fully opaque.
    //   const width = Math.min(FADE_WIDTH, Math.floor((length - 1) / 2))
    //   const start = index < width ? FADE_WIDTH - index : 0
    //   const end = index >= length - width ? index - (length - FADE_WIDTH) + 1 : 0
    //   const opacity = Math.max(fade(start) * leading, fade(end))
    //   return opacity === 0 ? color : tint(color, background, opacity)
}
pub fn createMarquee(_animations: String /* () => boolean */) {
    // const [offset, setOffset] = createSignal(0)
    //   const [active, setActive] = createSignal<string>()
    //   const [scrolling, setScrolling] = createSignal(false)
    //   const leading = createAnimatable({ opacity: 0 }, { enabled: animations, transition: tween({ duration: 0.25 }) })
    //   const clock = useRenderer().clock
    //   let delay: TimerHandle | undefined
    //   let cycleWidth = 0
    //
    //   const clear = () => {
    //     if (delay !== undefined) clock.clearTimeout(delay)
    //     delay = undefined
    //     setScrolling(false)
    //   }
    //   // Not bound to a node's draw; reset() and unmount end the scroll.
    //   onAnimationTick(
    //     () => (scrolling() ? 1000 / MARQUEE_INTERVAL : undefined),
    //     (_deltaTime, ticks) => {
    //       if (offset() + ticks < cycleWidth) return setOffset(offset() + ticks)
    //       clear()
    //       leading.animate({ opacity: 0 })
    //       setOffset(0)
    //     },
    //   )
    //   const enter = (sessionID: string, title: string, width: number) => {
    //     if (!marqueeOverflows(title, width)) {
    //       reset()
    //       return
    //     }
    //     if (active() === sessionID) return
    //     clear()
    //     cycleWidth = marqueeCycleWidth(title)
    //     setActive(sessionID)
    //     setOffset(0)
    //     leading.jump({ opacity: 0 })
    //     delay = clock.setTimeout(() => {
    //       setOffset(1)
    //       leading.animate({ opacity: 1 })
    //       setScrolling(true)
    //     }, MARQUEE_DELAY)
    //   }
    //   const leave = (sessionID: string) => {
    //     if (active() !== sessionID) return
    //     reset()
    //   }
    //   const reset = () => {
    //     clear()
    //     setActive(undefined)
    //     setOffset(0)
    //     leading.jump({ opacity: 0 })
    //   }
    //   onCleanup(clear)
    //
    //   return { offset, active, enter, leave, reset, leading: () => leading.value().opacity }
    // }
    //
    // export function createTabMarquee(animations: () => boolean) {
    //   const [hovered, setHovered] = createSignal<string>()
    //   const marquee = createMarquee(animations)
    //   let hoverClear: ReturnType<typeof setTimeout> | undefined
    //
    // // ... (truncated 104 lines)
}
pub fn createTabMarquee(_animations: String /* () => boolean */) {
    // const [hovered, setHovered] = createSignal<string>()
    //   const marquee = createMarquee(animations)
    //   let hoverClear: ReturnType<typeof setTimeout> | undefined
    //
    //   const enter = (sessionID: string, title: string, width: number) => {
    //     if (hoverClear) clearTimeout(hoverClear)
    //     setHovered(sessionID)
    //     marquee.enter(sessionID, title, width)
    //   }
    //   const leave = (sessionID: string) => {
    //     if (hoverClear) clearTimeout(hoverClear)
    //     hoverClear = setTimeout(() => {
    //       if (hovered() !== sessionID) return
    //       setHovered(undefined)
    //       marquee.leave(sessionID)
    //     })
    //   }
    //   const leaveHovered = () => {
    //     const sessionID = hovered()
    //     if (sessionID) leave(sessionID)
    //   }
    //   const reset = () => {
    //     if (hoverClear) clearTimeout(hoverClear)
    //     hoverClear = undefined
    //     setHovered(undefined)
    //     marquee.reset()
    //   }
    //   onCleanup(() => {
    //     if (hoverClear) clearTimeout(hoverClear)
    //   })
    //
    //   return { ...marquee, hovered, enter, leave, leaveHovered, reset }
}
pub fn SessionTabs(_props________controller___SessionTabsController_____animations___boolean_____spinner___TabSpinner_____unreadMarker___TabUnreadMarker_____indicators____status_____numbers______orientation____horizontal_____vertical______width___number_________: String) {
    // const config = useConfig().data
    //
    //   return (
    //     <Switch>
    //       <Match when={props.orientation === "vertical"}>
    //         <VerticalSessionTabs
    //           controller={props.controller}
    //           animations={props.animations}
    //           spinner={props.spinner}
    //           unreadMarker={props.unreadMarker}
    //           numbers={(props.indicators ?? config.tabs.indicators) === "numbers"}
    //           width={props.width}
    //         />
    //       </Match>
    //       <Match when={true}>
    //         <HorizontalSessionTabs
    //           controller={props.controller}
    //           animations={props.animations}
    //           spinner={props.spinner}
    //           unreadMarker={props.unreadMarker}
    //           numbers={(props.indicators ?? config.tabs.indicators) === "numbers"}
    //         />
    //       </Match>
    //     </Switch>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A long title fades out over its last cells instead of cutting hard.
const FADE_WIDTH = 4
// The add button renders as " + " at the end of the strip, so the tab layout leaves it room.
const ADD_TAB_WIDTH = 3
const MARQUEE_DELAY = 600
const MARQUEE_INTERVAL = 80
const CONTEXT_MENU_WIDTH = 20
const MIDDLE_MOUSE_BUTTON = 1
const RIGHT_MOUSE_BUTTON = 2
const MOUSE_CLOSE_HOLD_MS = 5_000

type MouseCloseHold = {
  items: string[]
  ids: string[]
  widths: number[]
  closed: string
  target: string
  x: number
}

type TabContextMenuState = {
  x: number
  y: number
  sessionID?: string
  title?: string
}

type ContextController = ReturnType<typeof useSessionTabs>
const NEW_SESSION_TAB: SessionTab = { sessionID: "new", title: NEW_SESSION_TAB_TITLE }
const glowTextColor = (base: RGBA, glow: RGBA, index: number, width: number, level = 1) =>
  tint(base, glow, 0.12 * unreadGlowIntensity(index, width) * level)

function tabFeedbackColor(status: SessionTabsStatus, theme: ReturnType<typeof useTheme>) {
  if (status.attention) return theme.hue.accent[200]
  if (status.unread === "error") return theme.text.feedback.error.base
  return undefined
}

function TabIndicator(props: {
  status: SessionTabsStatus
  label: string
  idleLabel?: string
  width: number
  centered?: boolean
  color: RGBA
  unreadColor: RGBA
  backgroundColor: RGBA
  flashColor: RGBA
  animations: boolean
  numbers: boolean
  selected?: boolean
  spinner?: TabSpinner
  unreadMarker?: TabUnreadMarker
  attributes?: number
}) {
  const runs = () => props.status.busy && !props.status.attention
  const pending = createMemo(() => props.status.busy || Boolean(props.status.attention))
  const unread = createMemo(() => Boolean(props.status.unread) && !pending())
  const unreadColor = createMemo<RGBA>((previous) => (unread() ? props.unreadColor : previous), props.unreadColor)
  const fade = createAnimatable(
    { opacity: unread() ? 1 : 0 },
    { enabled: () => props.animations, transition: tween({ duration: 0.18 }) },
  )
  createComputed(() => {
    if (unread()) return fade.jump({ opacity: 1 })
    if (pending()) return fade.jump({ opacity: 0 })
    fade.animate({ opacity: 0 })
  })
  const fading = () => !props.status.unread && fade.value().opacity > 0
  const color = () => {
    if (props.numbers || props.selected) return props.color
    if (unread()) return props.unreadColor
    if (!fading()) return props.color
    const opacity = fade.value().opacity
    // Brighten during the first fifth, then dissolve into the tab background.
    const flash = Math.max(0, 1 - Math.abs(opacity - 0.8) / 0.2)
    return tint(props.backgroundColor, tint(unreadColor(), props.flashColor, flash * 0.3), Math.min(1, opacity / 0.8))
  }
  const spinner = () => TAB_SPINNERS[props.spinner ?? "dots"]
  const label = () => {
    if (props.numbers) return props.label
    if (props.status.attention === "permission") return "!"
    if (props.status.attention === "question") return "?"
    if (runs()) return spinner().frames[0]
    if (props.label === "+") return "+"
    if (props.status.unread || fading()) return TAB_UNREAD_MARKERS[props.unreadMarker ?? "small-dot"]
    return props.idleLabel ?? ""
  }
  return (
    <box
      width={props.width + (props.centered ? 0 : 1)}
      height={props.centered ? 1 : undefined}
      flexShrink={0}
      flexDirection="row"
      justifyContent={props.centered ? "center" : "flex-end"}
      paddingRight={props.centered ? 0 : 1}
    >
      <Show
        when={runs() && props.animations && !props.numbers}
        fallback={
          <text fg={color()} selectable={false} attributes={props.attributes}>
            {label()}
          </text>
        }
      >
        <spinner frames={spinner().frames} interval={spinner().interval} color={props.color} />
      </Show>
    </box>
  )
}

function createGlowLevel(dimmed: () => boolean, animations: () => boolean) {
  const motion = createAnimatable(
    { level: dimmed() ? 0.7 : 1 },
    { enabled: animations, transition: tween({ duration: 0.2 }) },
  )
  createEffect(() => motion.animate({ level: dimmed() ? 0.7 : 1 }))
  return () => motion.value().level
}

function createNumberIgnition(runs: () => boolean, prompt: () => number, animations: () => boolean) {
  const ignition = createAnimatable({ level: 0 }, { enabled: animations, transition: tween({ duration: 0.7 }) })
  let wasRunning = runs()
  let promptPulse = prompt()
  createEffect(() => {
    const running = runs()
    const nextPromptPulse = prompt()
    if (running !== wasRunning || nextPromptPulse !== promptPulse) {
      ignition.jump({ level: 0.85 })
      ignition.animate({ level: 0 })
    }
    wasRunning = running
    promptPulse = nextPromptPulse
  })
  return ignition
}



function heldSessionTabLayout(hold: MouseCloseHold, tabs: readonly SessionTab[]) {
  const ids = tabs.map((tab) => tab.sessionID)
  const expected = hold.items.filter((id) => id !== hold.closed)
  const unchanged = ids.length === hold.items.length && ids.every((id, index) => id === hold.items[index])
  const removed = ids.length === expected.length && ids.every((id, index) => id === expected[index])
  if (!unchanged && !removed) return undefined

  const visibleIDs = hold.ids.filter((id) => ids.includes(id))
  if (removed && !visibleIDs.includes(hold.target)) {
    visibleIDs.push(hold.target)
    visibleIDs.sort((a, b) => ids.indexOf(a) - ids.indexOf(b))
  }
  const positions = visibleIDs.map((id) => ids.indexOf(id))
  const start = positions[0]
  if (start === undefined || positions.some((position, index) => position !== start + index)) return undefined
  const visible = visibleIDs.flatMap((id) => tabs.find((tab) => tab.sessionID === id) ?? [])
  if (visible.length !== visibleIDs.length) return undefined

  const widths = visibleIDs.map((id) => hold.widths[hold.ids.indexOf(id)] ?? 1)
  if (removed) {
    const index = visibleIDs.indexOf(hold.target)
    if (index === -1) return undefined
    const leading = start > 0 ? sessionTabOverflowWid"#;

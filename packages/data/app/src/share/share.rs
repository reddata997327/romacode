//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/share/share.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import "./share.css"
//   import { batch, createEffect, createMemo, createSignal, For, on, onCleanup, onMount, Show, type JSX } from "solid-js"
//   import {
//   import { embedSnippet, embedUrl } from "./embed"
//   import { useI18n } from "../context/i18n"
//   import { useLanguage } from "../context/language"
//   import { translate } from "../i18n"
//   import { route, type Locale } from "../lib/language"
//   import { cardLogos, loadShareLogos } from "./logos"
//   import { cycleShareOption, designMode, designOnly, setShareOption, shareControls, shareOptions } from "./design"
//   import { shareTracks, type ShareTrack } from "./music"
//   import type { ShareView } from "./embed"
//   import { loadSpectrum, type Spectrum } from "./spectrum"
//   import { ShareCalendar, shareDayLabel, shareRangeLabel } from "./calendar"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ShareDraft = String /* Omit<ShareCard, "updatedAt" | "url"> & {
  view?: ShareView
  variant?: (focus: ShareFocus) => ShareDraft | undefined
  models?: { value: string */; // original: type ShareDraft = Omit<ShareCard, "updatedAt" | "url"> & {
  view?: ShareView
  variant?: (focus: ShareFocus) => ShareDraft | undefined
  models?: { value: string
pub type ShareFocus = String /* { day?: number */; // original: type ShareFocus = { day?: number
pub fn ShareButton(_props: String /* { card: (locale: Locale) => ShareDraft | undefined; label: string } */) {
    // const language = useLanguage()
    //   const i18n = useI18n()
    //   let element: HTMLButtonElement | undefined
    //   onMount(() => {
    //     if (!element) return
    //     const entry = { element, card: () => props.card(language.locale()) }
    //     sections.add(entry)
    //     onCleanup(() => sections.delete(entry))
    //   })
    //   return (
    //     <button
    //       ref={element}
    //       type="button"
    //       data-component="share-button"
    //       aria-label={props.label}
    //       title={props.label}
    //       aria-haspopup="dialog"
    //       aria-expanded={request() !== undefined && request()?.id === props.card(language.locale())?.id ? "true" : "false"}
    //       onClick={(event) => {
    //         const card = props.card(language.locale())
    //         if (!card) return
    //         opener = event.currentTarget
    //         setRequest(card)
    //       }}
    //     >
    //       <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
    //         <g fill="none" stroke="currentColor" stroke-width="1.5">
    //           {/* The share sign: an arrow rising out of a tray. * /}
    //           <path d="M8 1.75v8.5M5.25 4.5 8 1.75l2.75 2.75M2.75 9v4.25h10.5V9" />
    //         </g>
    //       </svg>
    //       <span>{i18n.t("share.open")}</span>
    //     </button>
    //   )
}
// (translation of export `ShareDialog` fell back to source preservation: ';')
pub const SHAREDIALOG_ORIGINAL: &str = r#"export function ShareDialog(props: { updatedAt: string | null;"#;

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `view` is the range the section showed, so an embed of it can show the same. `variant` makes the card again for a
// focus, for the editor's Date, Lead and Highlight rows (share/sections.ts). `models` are the ones Highlight offers.
 label: string; detail?: string }[]
}

/**
 * One column of a bar chart (`day`) instead of the whole range, whether to lead with the top series or the total, and
 * a model to highlight (its ID) on a ranked card.
 */
 lead?: "top" | "total"; model?: string }

const [request, setRequest] = createSignal<ShareDraft>()
let opener: HTMLElement | undefined
// Every share button on the page, so the editor's arrows can step from one section to the next.
const sections = new Set<{ element: HTMLElement; card: () => ShareDraft | undefined }>()

// The next section along in page order, wrapping round at either end, skipping any with nothing to share yet.
function step(direction: 1 | -1) {
  const order = [...sections]
    .filter((item) => item.element.isConnected)
    .toSorted((a, b) => (a.element.compareDocumentPosition(b.element) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1))
  const current = order.findIndex((item) => item.element === opener)
  const next = order
    .map((_, offset) => order[(current + direction * (offset + 1) + order.length * 2) % order.length]!)
    .find((item) => item.card())
  if (!next) return
  opener = next.element
  setRequest(next.card())
}

/**
 * The share icon in a section's heading. `card` reads the section's current view when it's pressed, in the page's
 * language.
 */


const sizes = [
  { value: "4:5", label: "share.size.feed" },
  { value: "1:1", label: "share.size.square" },
  { value: "9:16", label: "share.size.story" },
  { value: "16:9", label: "share.size.wide" },
] as const

const layouts = [
  { value: "headline", label: "share.layout.headline" },
  { value: "number", label: "share.layout.number" },
  { value: "chart", label: "share.layout.title" },
] as const

/**
 * The share editor, mounted once on the page: the card in the middle, its options beside it (under it on phones, one
 * group at a time), and Copy link and Export in the top bar. Images and videos come from the same drawing code as
 * the preview (card.ts).
 */
 url: string }) {
  const i18n = useI18n()
  const language = useLanguage()
  let dialog: HTMLDialogElement | undefined
  let preview: HTMLCanvasElement | undefined
  // The card's width on screen, for the embed code under it to match.
  const [cardBox, setCardBox] = createSignal({ left: 0, top: 0, width: 0, height: 0 })
  const cardWidth = () => cardBox().width
  // The fill of the thin bar under the card that follows the video preview as it plays.
  let playhead: HTMLElement | undefined
  let audio: HTMLAudioElement | undefined
  const [format, setFormat] = createSignal<"image" | "video" | "embed">("video")
  const [snippet, setSnippet] = createSignal("")
  const [copied, setCopied] = createSignal(false)
  const [notice, setNotice] = createSignal<string>()
  const [rendering, setRendering] = createSignal<number>()
  // Cancel shows on hover only once the pointer has left the button since Export was pressed, so the press that
  // started the render doesn't flash Cancel under it.
  const [cancelReady, setCancelReady] = createSignal(false)
  const [ready, setReady] = createSignal(false)
  const [playing, setPlaying] = createSignal(true)
  // The chosen track, and whether the video is muted; muting keeps the choice for unmuting.
  const [track, setTrack] = createSignal(shareTracks[0]?.id ?? "")
  const [muted, setMuted] = createSignal(false)
  // The track under the pointer in the open music list, playing in place of the chosen one until the list closes.
  const [hovered, setHovered] = createSignal<string>()
  // The open dropdown or the date picker, by id; one at a time.
  const [menu, setMenu] = createSignal<string>()
  // The editor opens on the card alone, the modal hugging it, with Close, Mute, Shuffle, Customize and Export; Customize
  // reveals every setting, and the modal grows to its full size around them.
  const [customizing, setCustomizing] = createSignal(false)
  const [viewport, setViewport] = createSignal<{ width: number; height: number }>()
  onMount(() => {
    const measure = () => setViewport({ width: innerWidth, height: innerHeight })
    measure()
    addEventListener("resize", measure)
    onCleanup(() => removeEventListener("resize", measure))
  })
  // The card as large as the full modal would show it, with the stage's padding across, and down the bar over it, the
  // stage's padding and the section arrows under it (share.css). Never narrower than the bar's own buttons need.
  const hug = () => {
    const view = viewport()
    if (!view) return undefined
    const full = { width: Math.min(1200, view.width - 160), height: Math.min(800, view.height - 128) }
    const across = 64
    const down = 52 + 64 + 12 + 64
    const [width, height] = size()
    const scale = Math.min(1, (full.width - across) / width, (full.height - down) / height)
    return { width: Math.max(400, Math.round(width * scale + across)), height: Math.round(height * scale + down) }
  }
  const customize = () => {
    setCustomizing(true)
    // Its button goes, so the focus moves on to the first setting.
    requestAnimationFrame(() => bar?.querySelector<HTMLElement>("[data-slot=dropdown-trigger]")?.focus())
  }

  // The bar compacts only when it has to: its full layout first, then step by step (share.css data-compact) until it
  // fits on one row. On phones the settings are in the sheet and this stays off.
  let bar: HTMLDivElement | undefined
  const fitBar = () => {
    if (!bar) return
    const wide = matchMedia("(min-width: 761px)").matches
    const rows = () => {
      const items = [...bar!.children].filter(
        (item): item is HTMLElement => item instanceof HTMLElement && item.offsetParent !== null,
      )
      return new Set(items.map((item) => item.offsetTop)).size
    }
    for (const level"#;

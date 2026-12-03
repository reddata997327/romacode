//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/voice/voice-mode.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import "./voice-mode.css"
//   import { useI18n } from "~/context/i18n"
//   import { createEffect, createSignal, For, on, onCleanup, onMount, Show } from "solid-js"
//   import { drawScope, loudness, Scope, AutoLevel, type ScopeStage } from "./dot-scope"
//   import { OrbRenderer, OrbSim, type OrbState } from "./wisp-orb"
//   import { setVoicePhase, voiceLevel, voicePhase, voiceSessionKey } from "./state"
//   import { siteSettings } from "../settings"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn VoiceMode() {
    // const i18n = useI18n()
    //   const props = {
    //     get captions() {
    //       return siteSettings.voiceCaptions
    //     },
    //   }
    //   // Restored from an earlier page load: paused, with no microphone until the orb is clicked.
    //   const [status, setStatus] = createSignal<Status>(voicePhase() === "active" ? "paused" : "connecting")
    //   const [failure, setFailure] = createSignal<Failure>()
    //   // What the user is saying: the settled words, then the words still being recognised.
    //   const [heardFinal, setHeardFinal] = createSignal("")
    //   const [heardInterim, setHeardInterim] = createSignal("")
    //   const heard = () => heardFinal() + heardInterim()
    //   const setHeard = (text: string, interim = "") => {
    //     setHeardFinal(text)
    //     setHeardInterim(interim)
    //   }
    //   // Hex's section in the popover: shown from the first question on, until dismissed (both per session).
    //   const [hexShown, setHexShown] = createSignal(false)
    //   // Hex's section comes in once the user has actually spoken in this voice session: the first final
    //   // recognised utterance. Interim words and example chips don't count. "Maybe later" hides it for the visit.
    //   const spoke = () => {
    //     if (sessionStorage.getItem(hexDismissedKey) !== "1") setHexShown(true)
    //   }
    //   const [answer, setAnswer] = createSignal<Answer>()
    //   const [spoken, setSpoken] = createSignal(0)
    //   // After an answer: its links, and once per session the line about Hex.
    //   const [asked, setAsked] = createSignal(false)
    //   const [tail, setTail] = createSignal<{ links: Answer["links"]; hex: boolean }>()
    //   const [captionShown, setCaptionShown] = createSignal(false)
    //   const [scopeShown, setScopeShown] = createSignal(false)
    //   const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches
    //   const darkQuery = matchMedia("(prefers-color-scheme: dark)")
    //   const phoneQuery = matchMedia("(max-width: 40rem)")
    //   const coarse = matchMedia("(pointer: coarse)")
    //   // The hover explainer is for mouse and trackpad only; touch goes straight to the browser's prompt.
    //   const finePointer = matchMedia("(hover: hover) and (pointer: fine)")
    //   const hexTitle = `Like talking to your ${matchMedia("(pointer: coarse)").matches ? "device" : "computer"}?`
    //   const capabilities = fetch("/api/voice/capabilities")
    //     .then((response) => response.json() as Promise<{ speech: boolean; transcribe: boolean; model: boolean }>)
    //     .catch(() => ({ speech: false, transcribe: false, model: false }))
    //   // A dev-only stand-in for speech recognition (for recordings in headless browsers, which have none):
    //   // ?voice-script=<question> "hears" that question while the microphone has a voice on it.
    //   const script = import.meta.env.DEV ? new URLSearchParams(location.search).get("voice-script") : null
    //
    //   let orbCanvas!: HTMLCanvasElement
    //   let orbButton: HTMLButtonElement | undefined
    //   let scopeCanvas!: HTMLCanvasElement
    //   let hexLink!: HTMLAnchorElement
    //   let topBox!: HTMLDivElement
    //   let sheet: HTMLElement | undefined
    //   let caption: HTMLDivElement | undefined
    //   let stream: MediaStream | undefined
    //   let audio: AudioContext | undefined
    //   let micAnalyser: AnalyserNode | undefined
    //   let playAnalyser: AnalyserNode | undefined
    //   const samples = new Float32Array(1024)
    //   let hearing: Hearing = "speech"
    //   let recognition: SpeechRecognitionLike | undefined
    //   let retryTimer: ReturnType<typeof setTimeout> | undefined
    // // ... (truncated 67 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Voice mode: ask Romacode questions out loud. The footer's voice button (or, with Design mode's
 * voiceOrb "always", the resting orb) asks the browser for the microphone; then the orb from
 * Romacode Mobile sits alone in the bottom-right corner, and Hex's Dot scope shows the voice at the
 * top of the window, with the status and captions in one line under it. The scope links to Hex.
 *
 * Hearing: the browser's SpeechRecognition; without it, a recording sent to /api/voice/transcribe
 * (ElevenLabs Scribe, when the server has a key). Answers come from /api/voice/answer. Speaking:
 * the answer's pre-generated ElevenLabs audio, then /api/voice/speech, then speechSynthesis.
 */

type Status = "connecting" | "listening" | "thinking" | "speaking" | "paused" | "failed"
type Answer = {
  id: string
  text: string
  speech: string
  links: { label: string; href: string }[]
  audio: string | null
}
type Hearing = "speech" | "recorder" | "script"
// Why voice mode can't listen, in the user's terms.
type Failure = "blocked" | "no-mic" | "disconnected" | "unsupported" | "service" | "answers" | "in-app" | "insecure"

// The platforms whose mic quirks voice mode handles. In-app browsers (Instagram, Facebook, LinkedIn,
// TikTok, Snapchat, Line and Android WebViews) usually can't record or recognise speech at all.
const ua = typeof navigator === "undefined" ? "" : navigator.userAgent
const ios =
  /iPhone|iPad|iPod/.test(ua) ||
  (/Macintosh/.test(ua) && typeof navigator !== "undefined" && navigator.maxTouchPoints > 1)
const android = /Android/.test(ua)
const inApp = /FBAN|FBAV|FB_IAB|Instagram|LinkedInApp|Snapchat|musical_ly|BytedanceWebview|TikTok|\bLine\/|; wv\)/.test(
  ua,
)

const failures: Record<Failure, [string, string]> = {
  blocked: [
    "Microphone blocked",
    ios
      ? "In Safari, tap aA in the address bar, then Website Settings › Microphone › Allow, and tap the orb again."
      : android
        ? "Tap the lock icon in the address bar, then Permissions › Microphone › Allow, and tap the orb again."
        : "Allow the microphone for this site in the address bar, then try again.",
  ],
  "in-app": [
    "This app's browser can't use the microphone",
    ios ? "Open this page in Safari to talk to Romacode." : "Open this page in Chrome to talk to Romacode.",
  ],
  insecure: ["Voice needs a secure connection", "Open this page over HTTPS to use the microphone."],
  "no-mic": ["No microphone", "Connect a microphone, then try again."],
  disconnected: ["Microphone disconnected", "Connect your microphone again, then try again."],
  unsupported: ["Voice isn't supported in this browser", "Try Chrome, Edge or Safari to talk to Romacode."],
  service: [
    "Speech recognition isn't responding",
    "Your browser's speech service didn't answer. Try again in a moment.",
  ],
  answers: ["Couldn't get an answer", "The answers didn't load. Try again in a moment."],
}

const hexUrl = "https://anoma.ly/hex"
const hexKey = "romacode-voice-hex-line-shown"
const hexDismissedKey = "romacode-voice-hex-dismissed"
const examples = ["What is Romacode?", "Which models can I use?", "Is there a mobile app?"]


  createEffect(on([voicePhase, status, () => siteSettings.voiceOrbShadow], kick, { defer: true }))
  // A stopped loop still redraws for a theme change or a new window size.
  onMount(() => {
    const site = document.querySelector("[data-site]")
    const themes = new MutationObserver(kick)
    if (site) themes.observe(site, { attributes: true, attributeFilter: ["data-theme"] })
    darkQuery.addEventListener("change", kick)
    window.addEventListener("resize", kick)
    onCleanup(() => {
      themes.disconnect()
      darkQuery.removeEventListener("change", kick)
      window.removeEventListener("resize", kick)
    })
  })

  const loop = (now: number) => {
    const dt = last ? Math.min((now - last) / 1000, 0.1) : 0
    last = now
    schedule(now)
    const s = status()
    const micDb = s === "paused" ? -120 : meter(micAnalyser)
    const speaking = s === "speaking"
    const playDb = speaking ? (playAnalyser ? meter(playAnalyser) : syntheticDb(now)) : -120
    const user = s === "listening" ? micLevel.step(micDb, Math.max(dt, 1 / 240)) : 0
    const agent = speaking ? clamp((playDb + 50) / 36, 0, 1) : 0
    voiceLevel.value = speaking ? agent : user
    listenForVoice(user, dt)
    if (player && speaking && player.duration) setSpoken(player.currentTime / player.duration)
    sim.step(dt, user, agent, orbState(), reduced)
    // Idle and paused, the orb is a plain circle; it crossfades (200 ms) into the live orb.
    const solidTarget = voicePhase() !== "active" || s === "paused" || s === "failed" ? 1 : 0
    solid = reduced ? solidTarget : clamp(solid + Math.sign(solidTarget - solid) * (dt / 0.2), 0, 1)
    if (Math.abs(solid - solidTarget) < 0.01) solid = solidTarget
    renderer?.draw(sim, isDark(), siteSettings.voiceOrbShadow / 100, solid)
    const stage: ScopeStage =
      s === "thinking" ? "processing" : speaking ? "speaking" : s === "failed" ? "failed" : "recording"
    // Idle and paused, the pill fades away; it comes back with listening. Once it has faded out and
    // been cleared, neither its simulation nor its drawing runs.
    const pill = voicePhase() === "active" && s !== "paused"
    if (pill || !scope.settled || !scopeCleared) {
      scope.advance(dt, stage, pill, speaking ? playDb : micDb, reduced)
      drawScope(scopeCanvas, scope, isDark(), 1.5)
      scopeCleared = scope.settled
      const shown = scope.opacity.x > 0.5
      if (shown !== scopeShown()) setScopeShown(shown)
      if (shown) hexLink.style.width = `${Math.max(scope.width.x, 26) * 1.5 * scope.scale.x}px`
      if (scope.opacity.x > 0.002) placeTop()
    }
  }

  // On phones the pill sits 8px below whatever is stuck to the top of the window: the top bar, the
  // announcement banner, and on legal pages the breadcrumb and view tabs once they stick. The canvas
  // has 16.5px above the pill. Desktop "#;

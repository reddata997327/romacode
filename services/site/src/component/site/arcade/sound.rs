//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/arcade/sound.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createEffect, createSignal } from "solid-js"
//   import { siteSettings } from "../settings"
//   import { mediaUrl } from "~/lib/media"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type SoundName = String /* | "ambience"
  | "coin-pickup"
  | "coin-insert"
  | "coin-reject"
  | "power-up"
  | "glitch"
  | "boot"
  | "start"
  | "menu-move"
  | "menu-select"
  | "power-off" */; // original: type SoundName = | "ambience"
  | "coin-pickup"
  | "coin-insert"
  | "coin-reject"
  | "power-up"
  | "glitch"
  | "boot"
  | "start"
  | "menu-move"
  | "menu-select"
  | "power-off"
pub const audible_SOURCE: &str = r#"() => running() && !muted()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn startAudio() {
    // setMutedSignal(localStorage.getItem(muteKey) === "1")
    //   context = new AudioContext()
    //   master = context.createGain()
    //   master.gain.value = level()
    //   master.connect(context.destination)
    //   effects = context.createGain()
    //   effects.gain.value = siteSettings.arcadeSfx / 100
    //   effects.connect(master)
    //   // Settings › 404 arcade volumes apply live.
    //   createEffect(() => {
    //     const volume = level()
    //     const ambience = ambienceLevel()
    //     const sfx = siteSettings.arcadeSfx / 100
    //     if (!context || !master || !effects) return
    //     master.gain.setTargetAtTime(volume, context.currentTime, 0.05)
    //     effects.gain.setTargetAtTime(sfx, context.currentTime, 0.05)
    //     if (ambienceGain && !ducked) ambienceGain.gain.setTargetAtTime(ambience, context.currentTime, 0.1)
    //   })
    //   context.onstatechange = () => {
    //     setRunning(context?.state === "running")
    //     if (context?.state === "running") startAmbience()
    //   }
    //   setRunning(context.state === "running")
    //   void load()
    //   const gesture = () => unlockAudio()
    //   for (const type of ["pointerdown", "keydown", "touchstart"]) window.addEventListener(type, gesture, { capture: true })
    //   return () => {
    //     for (const type of ["pointerdown", "keydown", "touchstart"])
    //       window.removeEventListener(type, gesture, { capture: true })
    //     ambienceSource?.stop()
    //     void context?.close()
    //     context = undefined
    //   }
}
pub fn unlockAudio() {
    // if (context && context.state !== "running") void context.resume()
}
pub fn setMuted(_value: bool) {
    // setMutedSignal(value)
    //   localStorage.setItem(muteKey, value ? "1" : "0")
}
pub fn duckAmbience(_value: bool) {
    // ducked = value
    //   if (!context || !ambienceGain) return
    //   ambienceGain.gain.setTargetAtTime(value ? 0 : ambienceLevel(), context.currentTime, 0.3)
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PreferredVariantItem {
    pub boot: String,
    pub coin_pickup: String,
}

pub fn preferredVariant() -> Vec<PreferredVariantItem> {
    vec![
        PreferredVariantItem { boot: "boot-post", coin_pickup: "coin-pickup-slide" },
    ]
}
pub fn play(_name: String /* Exclude<SoundName */, __ambience__: String, _delay___0: String) {
    // if (!context || !effects || context.state !== "running") return
    //   const at = context.currentTime + delay
    //   const buffer = buffers.get(name)
    //   if (buffer) {
    //     const source = context.createBufferSource()
    //     source.buffer = buffer
    //     const gain = context.createGain()
    //     gain.gain.value = volumes.get(name) ?? 0.8
    //     source.connect(gain).connect(effects)
    //     source.start(at)
    //     return
    //   }
    //   synth[name](context, effects, at)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The arcade's sound. Recorded sounds come from /arcade404/audio/manifest.json; anything missing
 * there is synthesised with Web Audio. The ambience tries to start on arrival; browsers block that
 * until a gesture, so the first pointer or key press anywhere starts it. Mute persists.
 */

const muteKey = "romacode-arcade-muted"
const names: SoundName[] = [
  "ambience",
  "coin-pickup",
  "coin-insert",
  "coin-reject",
  "power-up",
  "glitch",
  "boot",
  "start",
  "menu-move",
  "menu-select",
  "power-off",
]
const [muted, setMutedSignal] = createSignal(false)
const [running, setRunning] = createSignal(false)
let context: AudioContext | undefined
let master: GainNode | undefined
// Sound effects (everything but the ambience), so Settings › Sound effects scales them together.
let effects: GainNode | undefined
let ambienceGain: GainNode | undefined
let ambienceSource: AudioBufferSourceNode | undefined
let ducked = false
const buffers = new Map<SoundName, AudioBuffer>()
const volumes = new Map<SoundName, number>()

/** True while sound is actually audible: not muted, and the browser let the context start. */
export { muted }

/** Set up on mount: read the mute choice, try to start (autoplay), and fall back to the first gesture. */


/** Inside a gesture: browsers allow the context to start now. */




// The overall level (mute and Settings › Volume) and the room tone's (its recording's own level
// scaled by Settings › Ambience).
const level = () => (muted() ? 0 : siteSettings.arcadeVolume / 100)
const ambienceLevel = () => (volumes.get("ambience") ?? 0.5) * (siteSettings.arcadeAmbience / 100)

/** Lower the room tone while a game plays its own sound. */


async function load() {
  const manifest = await fetch("/arcade404/audio/manifest.json")
    .then((response) => (response.ok ? (response.json() as Promise<unknown>) : undefined))
    .catch(() => undefined)
  await Promise.all(
    entries(manifest).map(async ([name, file, volume]) => {
      const data = await fetch(new URL(file, new URL("/arcade404/audio/", location.href)))
        .then((response) => (response.ok ? response.arrayBuffer() : undefined))
        .catch(() => undefined)
      if (!data || !context) return
      const buffer = await context.decodeAudioData(data).catch(() => undefined)
      if (!buffer) return
      buffers.set(name, buffer)
      if (volume !== undefined) volumes.set(name, volume)
    }),
  )
  startAmbience()
}

type Files = { webm?: string; mp3?: string }
type Manifest = {
  sounds?: Record<
    string,
    { files?: Files; volume?: number; variants?: { id: string; files?: Files; volume?: number }[] }
  >
}

/**
 * The chosen take where the manifest offers several (the user's picks): the token sliding across
 * the dusty floor and a light clink, and a 1980s PC power-on (switch, fan, drive, one beep, seeks).
 * Exported so every arcade version plays the same sounds.
 */
// manifest.json: { sounds: { name: { files: { webm, mp3 }, volume, variants? } } }. Opus in WebM
// where the browser decodes it, MP3 elsewhere (Safari).
function entries(manifest: unknown): [SoundName, string, number | undefined][] {
  const opus = new Audio().canPlayType('audio/webm; codecs="opus"') === "probably"
  return Object.entries((manifest as Manifest | undefined)?.sounds ?? {}).flatMap(([name, sound]) => {
    if (!names.includes(name as SoundName)) return []
    const variant = sound.variants?.find((item) => item.id === preferredVariant[name as SoundName])
    const files = variant?.files ?? sound.files
    const file = (opus ? files?.webm : undefined) ?? files?.mp3 ?? files?.webm
    if (!file) return []
    return [
      [name as SoundName, mediaUrl(file), variant?.volume ?? sound.volume] as [SoundName, string, number | undefined],
    ]
  })
}

function startAmbience() {
  if (!context || !master || ambienceSource || context.state !== "running") return
  ambienceGain = context.createGain()
  ambienceGain.gain.value = 0
  ambienceGain.connect(master)
  const buffer = buffers.get("ambience")
  if (buffer) {
    ambienceSource = context.createBufferSource()
    ambienceSource.buffer = buffer
    ambienceSource.loop = true
    ambienceSource.connect(ambienceGain)
    ambienceSource.start()
  } else {
    // A synthesised room tone: a low hum and filtered noise, until (or unless) the recording loads.
    ambienceSource = noiseSource(context, 2)
    ambienceSource.loop = true
    const low = context.createBiquadFilter()
    low.type = "lowpass"
    low.frequency.value = 380
    const hum = context.createOscillator()
    hum.frequency.value = 60
    const humGain = context.createGain()
    humGain.gain.value = 0.05
    hum.connect(humGain).connect(ambienceGain)
    hum.start()
    ambienceSource.connect(low).connect(ambienceGain)
    ambienceSource.start()
    ambienceSource.onended = () => hum.stop()
    // Swap to the recording when it arrives.
    const swap = setInterval(() => {
      if (!buffers.has("ambience") || !context) return
      clearInterval(swap)
      ambienceSource?.stop()
      ambienceSource = undefined
      startAmbience()
    }, 1000)
  }
  if (!ducked) ambienceGain.gain.setTargetAtTime(ambienceLevel(), context.currentTime, 0.8)
}

/** Play a sound by name: the recording if it loaded, otherwise a synthesised stand-in. */


// ——— Synthesised stand-ins ———

function noiseSource(ctx: AudioContext, seconds: number) {
  const buffer = ctx.createBuffer(1, Math.ceil(ctx.sampleRate * seconds), ctx.sampleRate)
  const data = buffer.getChannelData(0)
  for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1
  const source = ctx.createBufferSource()
  source.buffer = buffer
  return source
}

function envelope(ctx: AudioContext, out: AudioNode, at: number, peak: number, attack: number, decay: number) {
  const gain = ctx.createGain()
  gain.gain.setValueAtTime(0.0001, at)
  gain.gain.exponentialRampToValueAtTime(peak, at + attack)
  gain.gain.exponentialRampToValueAtTime(0.0001, at + attack"#;

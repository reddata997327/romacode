//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/arcade/screen.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { useI18n } from "~/context/i18n"
//   import "./crt.css"
//   import { createEffect, createSignal, For, on, onCleanup, onMount, Show } from "solid-js"
//   import { siteSettings } from "../settings"
//   import { bootDuration, bootFrame } from "./boot"
//   import { GameFrame } from "./game-frame"
//   import { games, type Game } from "./games"
//   import { glass, glassClip } from "./geometry"
//   import { coinValues } from "./coin-tuning"
//   import { loadPixelLogo, PixelLogo, pixelLogo } from "./pixel-logo"
//   import { PixelText } from "./pixel-text"
//   import { play } from "./sound"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum ScreenState {
    404,
    Glitch,
    Boot,
    Start,
    Select,
    Play,
    Mobile,
}
impl ScreenState {
    pub fn as_str(&self) -> &'static str {
        match self {
            ScreenState::404 => "404",
            ScreenState::Glitch => "glitch",
            ScreenState::Boot => "boot",
            ScreenState::Start => "start",
            ScreenState::Select => "select",
            ScreenState::Play => "play",
            ScreenState::Mobile => "mobile",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MobileCopyItem {
    pub not_available: String,
    pub game_over: String,
}

pub fn mobileCopy() -> Vec<MobileCopyItem> {
    vec![
        MobileCopyItem { not_available: "{\"title\": \"Not available\", \"lines\": [\"On mobile\", \"Visit on desktop to play\"]}", game_over: "{\"title\": \"Game over\", \"lines\": [\"No games on mobile\", \"Visit on desktop to play\"]}" },
    ]
}
pub fn ArcadeScreen(_props______state__ScreenState___layout__number___reduced__boolean_______How_long_the_boot_runs__in_ms__Settings___Boot________bootDuration___number___game___Game___gpu___boolean___touch__boolean___onBooted________void___onStart________void___onSelect___game__Game_____void___onFrame___frame__HTMLIFrameElement___undefined_____void___ref___element__HTMLDivElement_____void__: String) {
    // const i18n = useI18n()
    //   const [active, setActive] = createSignal(0)
    //   // Small GPUs keep only the cheap parts of the CRT look (crt.css).
    //   const [lite, setLite] = createSignal(false)
    //   onMount(() => {
    //     const memory = (navigator as Navigator & { deviceMemory?: number }).deviceMemory
    //     setLite((memory !== undefined && memory <= 4) || navigator.hardwareConcurrency <= 4)
    //   })
    //   const tiles: HTMLButtonElement[] = []
    //   let startButton: HTMLButtonElement | undefined
    //
    //   createEffect(
    //     on(
    //       () => props.state,
    //       (state) => {
    //         // Focus follows the screen, so the keyboard path continues without a click.
    //         if (state === "start") requestAnimationFrame(() => startButton?.focus({ preventScroll: true }))
    //         if (state === "select") requestAnimationFrame(() => tiles[active()]?.focus({ preventScroll: true }))
    //       },
    //     ),
    //   )
    //
    //   const move = (step: number) => {
    //     const next = (active() + step + games.length) % games.length
    //     setActive(next)
    //     tiles[next]?.focus({ preventScroll: true })
    //     play("menu-move")
    //   }
    //
    //   return (
    //     <div
    //       ref={props.ref}
    //       data-component="arcade-screen"
    //       data-state={props.state}
    //       data-crt={siteSettings.arcadeCrt}
    //       data-crt-lite={lite() ? "" : undefined}
    //       data-design={props.state === "mobile" ? "arcadeCrt arcadeMobileCopy" : "arcadeCrt"}
    //       style={{
    //         width: `${glass.w * props.layout}px`,
    //         height: `${glass.h * props.layout}px`,
    //         "clip-path": glassClip,
    //       }}
    //     >
    //       <div data-slot="glass" />
    //
    //       <Show when={props.state === "404" || props.state === "glitch"}>
    //         <div data-slot="boot-404" aria-hidden="true">
    //           <PixelText text="404" class="arcade-big" />
    //           <span data-slot="prompt">
    //             <PixelText text="Insert coin" class="arcade-label" />
    //           </span>
    //         </div>
    //       </Show>
    //
    //       <Show when={props.state === "boot"}>
    //         <Boot reduced={props.reduced} duration={props.bootDuration ?? bootDuration} onDone={props.onBooted} />
    //       </Show>
    //
    //       <Show when={props.state === "start"}>
    //         <button
    // // ... (truncated 17 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** What the screen says on a phone, where the games do not run (Design mode › Arcade phone message). */
/**
 * Everything the CRT shows, drawn in code and clipped to the glass traced from the cabinet plate,
 * so effects never touch the bezel. It is laid out at `layout` px per world unit (the play zoom),
 * and the arcade scales it with the camera, so the game frame is 1:1 when playing.
 */
 timings in Settings › Coin › Title). */}
          <span data-slot="marquee">
            <span data-slot="logo-reveal" data-reveal={props.reduced ? "none" : siteSettings.arcadeLogoReveal}>
              <PixelLogo class="arcade-logo" />
              <Show when={!props.reduced && siteSettings.arcadeLogoReveal === "pixels"}>
                <LogoPixels duration={coinValues.title.reveal} order={coinValues.title.order} />
              </Show>
              <span data-slot="write-head" aria-hidden="true" />
            </span>
            <PixelText text="Arcade" class="arcade-subtitle" />
          </span>
          <PixelText text="Press start" class="arcade-press arcade-blink" />
        </button>
      </Show>

      <Show when={props.state === "select"}>
        <div
          data-slot="menu"
          role="group"
          aria-label={i18n.t("site.arcade.selectGameLabel")}
          onKeyDown={(event) => {
            if (event.key === "ArrowRight" || event.key === "ArrowDown") {
              event.preventDefault()
              move(1)
            }
            if (event.key === "ArrowLeft" || event.key === "ArrowUp") {
              event.preventDefault()
              move(-1)
            }
          }}
        >
          <PixelText text="Select game" class="arcade-title" />
          <div data-slot="tiles" style={{ "--index": active() }}>
            {/* One set of corner brackets for the whole row: it slides to the selected cover. */}
            <span data-slot="brackets" aria-hidden="true" />
            <For each={games}>
              {(game, index) => (
                <button
                  ref={(element) => (tiles[index()] = element)}
                  type="button"
                  data-slot="tile"
                  data-active={active() === index() ? "" : undefined}
                  tabIndex={active() === index() ? 0 : -1}
                  aria-label={`Play ${game.name}, ${game.genre.toLowerCase()}`}
                  onFocus={() => setActive(index())}
                  onPointerEnter={(event) => {
                    if (event.pointerType !== "mouse" || active() === index()) return
                    setActive(index())
                    play("menu-move")
                  }}
                  onClick={() => {
                    play("menu-select")
                    props.onSelect(game)
                  }}
                >
                  <span data-slot="cover">
                    <img src={game.cover} alt="" loading="lazy" decoding="async" />
                  </span>
                  <PixelText text={game.name} class="arcade-label" />
                </button>
              )}
            </For>
          </div>
          <PixelText text="< > choose  enter play" class="arcade-hint" />
        </div>
      </Show>

      <Show when={props.state === "mobile"}>
        <div data-slot="mobile" aria-hidden="true">
          <PixelText text={mobileCopy[siteSettings.arcadeMobileCopy].title} class="arcade-title" />
          <PixelText text={mobileCopy[siteSettings.arcadeMobileCopy].lines[0]} class="arcade-label" />
          <PixelText text={mobileCopy[siteSettings.arcadeMobileCopy].lines[1]} class="arcade-hint arcade-blink" />
        </div>
      </Show>

      <Show when={props.state === "play" && props.game}>
        {(game) => <GameFrame game={game()} gpu={props.gpu} touch={props.touch} onFrame={props.onFrame} />}
      </Show>

      <div data-slot="scanlines" aria-hidden="true" />
      <div data-slot="mask" aria-hidden="true" />
      <div data-slot="roll" aria-hidden="true" />
      <div data-slot="flicker" aria-hidden="true" />
      <div data-slot="curve" aria-hidden="true" />
      {/* The bezel lip's shadow on the glass edge, and the ?debug=screen outline: the painted opening
          (arcade.tsx sets the path for the shot it is in). */}
      <svg data-slot="lip" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
        <path data-slot="lip-shadow" d="" vector-effect="non-scaling-stroke" />
        <path data-slot="lip-debug" d="" vector-effect="non-scaling-stroke" />
      </svg>
      <div data-slot="sheen" aria-hidden="true" />
      <div data-slot="power" aria-hidden="true" />
    </div>
  )
}

/**
 * The wordmark's cell-by-cell reveal, like the site's pixel reveals: each lit cell of the 64-cell
 * logo pops on as a small square that grows to the full cell in 90 ms, in a noise order with a soft
 * left-to-right bias (`order` 0 is pure noise, 1 a clean sweep). One canvas over the logo (cheaper
 * than hundreds of animated cells), drawn for `duration` ms, then the logo's own SVG takes over. The
 * order is seeded per cell, so it is the same each time.
 */
function LogoPixels(props: { duration: number; order: number }) {
  let canvas: HTMLCanvasElement | undefined
  let frame = 0
  let disposed = false
  let shown: SVGSVGElement | undefined
  onCleanup(() => {
    disposed = true
    cancelAnimationFrame(frame)
    if (shown) shown.style.visibility = ""
  })
  // The logo is rasterised once, on first use; its svg mounts a frame after that.
  onMount(() => void loadPixelLogo().then(() => (frame = requestAnimationFrame(start))))
  const start = () => {
    const logo = pixelLogo
    const target = canvas
    const svg = target?.parentElement?.querySelector<SVGSVGElement>("svg")
    if (disposed || !logo || !target || !svg) return
    shown = svg
    const pop = 90
    const ratio = Math.min(2, devicePixelRatio || 1)
    const box = svg.getBoundingClientRect()
    // The svg's own layout size (the screen is transformed; offset sizes"#;

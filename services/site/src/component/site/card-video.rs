//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/card-video.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn cardVideo(_media: HTMLElement, _options____________Settings___Card_video_and_Card_hover__and_the_resting_loop_s_speed__Card_loop_speed__________mode__string_____hover__string_____loopSpeed__number_________The_video_is_the_product_demo__hovering_stops_the_loop_and_cuts_or_crossfades_to_it_________demo___boolean_________The_video_starts_on_the_loop_s_framing__so_the_swap_is_a_short_crossfade_________matchesLoop___boolean_________A_still_of_its_own__not_the_video_s_first_frame__so_it_always_fades_back_over_the_video_________still___boolean_________A_phone_or_tablet_platform__no_hover___as_well_as_touch_screens_________mobile__boolean____: String, _view____________Shows_or_hides_the_still__or_the_resting_loop__over_the_video_________still___shown__boolean_____void_________Starts_buffering_the_video__its_metadata_ahead_of_a_touch_card_s_sizzle__or_all_of_it_________preload___level___metadata_____auto______void_________On_touch_screens__the_video_plays_by_itself_as_the_sizzle_reel_________sizzle________void_________The_resting_loop__or_the_still__has_its_first_frame_________loaded________void____: String) {
    // const video = media.querySelector<HTMLVideoElement>("video:not([data-slot])")
    //   const idle = media.querySelector<HTMLVideoElement>('video[data-slot="still"]')
    //   const image = media.querySelector<HTMLImageElement>('img[data-slot="still"]:not([data-poster])')
    //   const card = media.closest<HTMLElement>('[data-component="product-card"]')
    //   const loop = !!idle
    //   const reduced = () => matchMedia("(prefers-reduced-motion: reduce)").matches
    //   // Reduced motion and Save-Data keep a card on its still: no resting loop and no sizzle.
    //   const cover = () =>
    //     reduced() || (navigator as Navigator & { connection?: { saveData?: boolean } }).connection?.saveData === true
    //   // Settings › Card hover: "match" keeps the short swap for hover videos that start on the loop's
    //   // framing; "fade" (default) crossfades from the loop to the video's start over 150ms; "cut" swaps instantly.
    //   const matching = !!options.matchesLoop && options.hover === "match"
    //   // Phones and tablets play the sizzle by visibility instead of hover.
    //   const sizzle = matchMedia("(hover: none), (pointer: coarse)").matches || options.mobile
    //   const fade = () => {
    //     if (sizzle) return 400
    //     if (options.demo) return options.hover === "cut" ? 0 : 320
    //     if (matching) return 120
    //     if (loop && options.hover === "cut") return 0
    //     if (loop && options.hover === "fade") return 150
    //     return 300
    //   }
    //   let frame = 0
    //   let timer: ReturnType<typeof setTimeout> | undefined
    //   let active = false
    //   let visible = false
    //   // The loop plays only once the page has loaded, so it never competes with the stills: it starts
    //   // from the frame the still shows.
    //   let ready = false
    //
    //   // The resting loop's speed. A new source resets playbackRate to defaultPlaybackRate, so both are
    //   // set, again on load. The hover videos are cut to hold each shot for its length, so they play at 1×.
    //   const speed = () => {
    //     if (!loop) return
    //     for (const [element, rate] of [
    //       [video, 1],
    //       [idle, options.loopSpeed],
    //     ] as const) {
    //       if (!element) continue
    //       element.defaultPlaybackRate = rate
    //       element.playbackRate = rate
    //     }
    //   }
    //   const rest = () => {
    //     if (!idle) return
    //     if (ready && visible && !active && options.mode !== "autoplay" && !cover()) return void idle.play().catch(() => {})
    //     idle.pause()
    //   }
    //   const stop = () => {
    //     cancelAnimationFrame(frame)
    //     clearTimeout(timer)
    //   }
    //   // Marks the card as active (hovered, focused or in view on touch) so CSS can bring back colour.
    //   const mark = (on: boolean) => media.toggleAttribute("data-active", on)
    //
    //   const enter = () => {
    //     mark(true)
    //     if (!video || options.mode === "autoplay" || reduced()) return
    //     active = true
    //     stop()
    // // ... (truncated 116 lines)
}
pub fn afterLoad(_run: String /* () => void */) {
    // if (document.readyState === "complete") return run()
    //   window.addEventListener("load", run, { once: true })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * What a card video does (CardVideo in products.tsx draws it, in the app and on the static pages):
 * it rests on its first frame and plays on hover or focus, so the still turns into motion without a
 * jump. On leave it either plays back to the start quickly ("hover · reverse") or the still fades
 * back over it ("hover · fade"). "autoplay" plays all the time. Reduced motion keeps the still.
 *
 * With a resting loop, the card shows the loop's first frame until the page has loaded, then plays
 * the loop while the card is on screen, crossfades to the video on hover and back on leave. Touch
 * screens have no hover: once most of the card is on screen it rests for 2s, then plays the video
 * (the sizzle reel) by itself. Reduced motion and Save-Data keep the first frame.
 *
 * No framework code: `view` shows the state, as signals in the app and attributes on the static
 * pages. `media` is the card's media box, holding the video, and the loop or the still. Returns its stop.
 */

  const outOfView = () => {
    mark(false)
    clearTimeout(wait)
    away = performance.now()
    video?.pause()
  }
  const watch = new IntersectionObserver(
    ([entry]) => {
      visible = entry.isIntersecting
      rest()
      if (!sizzle) return
      if (entry.intersectionRatio >= 0.6) inView()
      if (entry.intersectionRatio < 0.6) outOfView()
    },
    { threshold: [0, 0.6, 1] },
  )
  watch.observe(media)
  // On phones the sizzle's metadata loads a screen ahead of the card scrolling into view.
  const ahead = new IntersectionObserver(
    ([entry]) => {
      if (entry.isIntersecting && sizzle && !cover()) view.preload("metadata")
    },
    { rootMargin: "100% 50%" },
  )
  ahead.observe(media)
  const start = () => {
    ready = true
    rest()
  }
  afterLoad(start)

  return () => {
    window.removeEventListener("load", start)
    watch.disconnect()
    ahead.disconnect()
    clearTimeout(wait)
    stop()
    first?.removeEventListener(idle ? "loadeddata" : "load", view.loaded)
    video?.removeEventListener("loadedmetadata", speed)
    idle?.removeEventListener("loadedmetadata", speed)
    media.removeEventListener("pointerenter", pointerEnter)
    media.removeEventListener("pointerleave", pointerLeave)
    card?.removeEventListener("menuclose", menuClose)
    media.removeEventListener("focus", focus)
    media.removeEventListener("blur", leave)
  }
}

/** Runs `run` once the page's load event has fired (now, if it already has). */"#;

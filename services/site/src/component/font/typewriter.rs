//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/font/typewriter.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createEffect, on, onCleanup, onMount } from "solid-js"
//   import { fontContent, glyphs, type Letter } from "~/lib/font-content"
//   import { downloadFile, downloadFont, fontAsset } from "./download"
//   import { glyphMarkup } from "./glyph"
//   import { mapCharacter, mapVersion } from "./mapping"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn Typewriter() {
    // let canvas!: HTMLDivElement
    //   let input!: HTMLTextAreaElement
    //   let output!: HTMLDivElement
    //   let overlay!: HTMLCanvasElement
    //   let gifControl!: HTMLDivElement
    //   let gifButton!: HTMLButtonElement
    //   let gifTooltip!: HTMLSpanElement
    //   let downloadButton!: HTMLButtonElement
    //   let exportStatus!: HTMLSpanElement
    //   let fontStatus!: HTMLSpanElement
    //   let anagramStatus!: HTMLSpanElement
    //
    //   onMount(() => {
    //     let renderFrame = 0
    //     let composing = false
    //     let replaceDefaultOnType = true
    //     let hasEdited = false
    //     let gifRevealTimer: ReturnType<typeof setTimeout> | undefined
    //     let lastAnagram = ""
    //     let confettiSeed: number | undefined
    //     let confettiFrame = 0
    //     let celebration: { started: number } | undefined
    //     let inView = true
    //     let confetti: Confetti | undefined
    //     const loadConfetti = () => import(/* @vite-ignore * / fontAsset("confetti.mjs")) as Promise<Confetti>
    //
    //     const isPerfectAnagram = (text: string) => {
    //       const letters = text.toLowerCase().replace(/\s/gu, "")
    //       return letters !== "romacode" && letters.length === 8 && [...letters].sort().join("") === "cdeenoop"
    //     }
    //
    //     const keepCaretVisible = () => {
    //       if (document.activeElement !== input) return
    //       const caret = output.querySelector(".before-caret, .end-caret")
    //       if (!caret) return
    //       const rect = caret.getBoundingClientRect()
    //       const bounds = canvas.getBoundingClientRect()
    //       if (rect.bottom > bounds.bottom - 24 || rect.top < bounds.top + 24) caret.scrollIntoView({ block: "nearest" })
    //     }
    //
    //     const clearCelebration = () => {
    //       celebration = undefined
    //       for (const svg of output.querySelectorAll<SVGElement>(".glyph svg")) svg.style.removeProperty("transform")
    //     }
    //
    //     const animateLetters = (now: number) => {
    //       if (!celebration || !confetti) return
    //       const elapsed = now - celebration.started
    //       for (const [index, svg] of [...output.querySelectorAll<SVGElement>(".glyph[data-letter] svg")].entries()) {
    //         const motion = confetti.letterCelebrationAt(index, elapsed)
    //         const height = svg.parentElement!.getBoundingClientRect().height
    //         svg.style.transform = `translateY(${motion.lift * height}px) perspective(${height * confetti.LETTER_PERSPECTIVE}px) rotateX(${motion.rotation}rad) scale(${motion.scale})`
    //       }
    //     }
    //
    //     const updateCelebration = async () => {
    //       const text = input.value.toLowerCase().replace(/\s/gu, "")
    //       if (!isPerfectAnagram(input.value)) {
    //         lastAnagram = ""
    //         clearCelebration()
    // // ... (truncated 335 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const MAX_TYPE_SIZE = 161
const MIN_TYPE_SIZE = 49
const GIF_REVEAL_DELAY = 700

const initialLetters = [..."romacode"]
  .map(
    (letter, index) =>
      `<span class="glyph" data-index="${index}" data-letter="${letter}">${glyphMarkup(letter as Letter)}</span>`,
  )
  .join("")

type Motion = { rotation: number; lift: number; scale: number }
/** public/font/confetti.mjs, shared with the GIF worker. */
type Confetti = {
  CONFETTI_DURATION: number
  LETTER_PERSPECTIVE: number
  letterCelebrationAt: (index: number, elapsed: number) => Motion
  createConfetti: (seed: number) => unknown[]
  drawConfetti: (
    context: CanvasRenderingContext2D,
    particles: unknown[],
    elapsed: number,
    width: number,
    height: number,
  ) => void
}

/**
 * The font page's hero: type anything and it is set in the six letters. The text is a real
 * (hidden) textarea; the letters are drawn beside it. Exports the typing as a GIF or the current
 * map as an installable font. A perfect anagram of "romacode" sets off confetti.
 */


      try {
        composition.frames.push({ layout: measure("romacode"), delay: 900, caret: true })
        const typingFrames = Math.min(characters.length, 120)
        const counts = new Set(
          Array.from({ length: typingFrames }, (_, index) =>
            Math.ceil((characters.length * (index + 1)) / typingFrames),
          ),
        )
        // Don't skip the winning keystroke when a long composition batches letters.
        let letterCount = 0
        for (let index = 0; index < characters.length; index++) {
          if (!/\s/u.test(characters[index])) letterCount++
          if (letterCount === 8) {
            if (isPerfectAnagram(characters.slice(0, index + 1).join(""))) counts.add(index + 1)
            break
          }
        }
        let finalLayout: Layout | undefined
        let frame = 0
        for (const count of [...counts].sort((a, b) => a - b)) {
          const text = characters.slice(0, count).join("")
          finalLayout = measure(text)
          composition.frames.push({ layout: finalLayout, delay: 90, caret: true, anagram: isPerfectAnagram(text) })
          if (++frame % 8 === 0) await new Promise((resolve) => setTimeout(resolve, 0))
        }
        finalLayout ??= measure("")
        composition.frames.push(
          { layout: finalLayout, delay: 300, caret: false },
          { layout: finalLayout, delay: 300, caret: true },
          { layout: finalLayout, delay: 1500, caret: false },
        )
        // One horizontal zoom preserves the natural growth between keystrokes and enlarges short
        // compositions without resizing each prefix to fill the GIF.
        const widest = Math.max(...composition.frames.map((item) => item.layout.width))
        composition.scale = (width - composition.padding * 2) / widest
        return composition
      } finally {
        measurement.remove()
      }
    }

    // No focus on load: the hidden textarea would capture dictation and other system input. A
    // click or tap on the hero, or typing while it is in view, starts the editor.
    render()

    // A shuffled map redraws the letters typed so far.
    createEffect(on(mapVersion, scheduleRender, { defer: true }))

    onCleanup(() => {
      cancelAnimationFrame(renderFrame)
      cancelAnimationFrame(confettiFrame)
      clearTimeout(gifRevealTimer)
      document.removeEventListener("selectionchange", selectionChange)
      window.removeEventListener("keydown", keydown, true)
      visibility.disconnect()
      resize.disconnect()
    })
  })

  const claim = () => (
    <>
      A TYPEFACE WITH{" "}
      <span data-slot="count">
        {fontContent.combinations.base}
        <sup>{fontContent.combinations.exponent}</sup>
      </span>{" "}
      POSSIBLE COMBINATIONS
    </>
  )

  return (
    <section data-component="font-hero" aria-label="Logo typewriter">
      <h1 data-slot="sr-only">{fontContent.title}</h1>
      {/* The live page's layout: a canvas that fills the screen and scrolls on its own, with the
          claim centred in the top bar and the downloads on its right. */}
      <div ref={canvas} data-slot="canvas" tabIndex={-1}>
        <label data-slot="sr-only" for="font-typing-input">
          Type anything to create Romacode logo letters
        </label>
        <textarea
          ref={input}
          id="font-typing-input"
          data-slot="typing-input"
          autocomplete="off"
          autocapitalize="off"
          spellcheck={false}
        >
          romacode
        </textarea>
        {/* The server renders the starting wordmark, so the hero is never empty before hydration. */}
        <div ref={output} class="letter-output" aria-hidden="true" innerHTML={initialLetters} />
        {/* Phones show the claim under the wordmark instead of in the bar; CSS shows one of the two. */}
        <p data-slot="phone-copy">{claim()}</p>
      </div>
      <div data-slot="top-bar">
        <p data-slot="top-copy">{claim()}</p>
        <div data-slot="tools" role="group" aria-label="Canvas controls">
          <div ref={gifControl} class="gif-control" aria-hidden="true" inert>
            <button
              ref={gifButton}
              type="button"
              data-component="site-button"
              data-variant="neutral"
              aria-label="Download GIF"
              aria-describedby="font-export-tooltip"
            >
              <span>GIF</span>
              <span ref={gifTooltip} id="font-export-tooltip" data-slot="tooltip" role="tooltip">
                download gif
              </span>
            </button>
          </div>
          <button ref={downloadButton} type="button" data-component="site-button" aria-label="Download font">
            {fontContent.download}
            <DownloadIcon />
          </button>
        </div>
      </div>
      <canvas ref={overlay} data-slot="confetti" aria-hidden="true" hidden />
      <span ref={exportStatus} data-slot="sr-only" role=""#;

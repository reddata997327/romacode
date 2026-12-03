//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/font/analysis.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createSignal, For, Index, onMount, Show } from "solid-js"
//   import {
//   import { GlyphShape, Word } from "./glyph"
//   import { useVisible } from "~/component/site/visible"
//   import { Plate, useSeen } from "./plate"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn Analysis() {
    // let root: HTMLDivElement | undefined
    //   const seen = useSeen(() => root)
    //   const maxModules = Math.max(...letters.map((letter) => moduleCount(letter, "#") + moduleCount(letter, "+")))
    //   const maxFrequency = Math.max(...Object.values(letterFrequency))
    //   const maxBigram = Math.max(...Object.values(bigrams))
    //   return (
    //     <Plate id="analysis" tone="paper" lead={fontContent.analysis.lead} aside="8 figures · computed from the outlines">
    //       <div data-slot="charts" ref={root} data-seen={seen() ? "" : undefined}>
    //         <Figure
    //           index={1}
    //           title="Modules per glyph"
    //           note="Ink in blue, shade in grey. The n and the c are the lightest letters."
    //         >
    //           <div data-slot="bars" role="table" aria-label="Modules per glyph">
    //             <For each={letters}>
    //               {(letter, index) => (
    //                 <div data-slot="bar-row" role="row" style={{ "--i": index() }}>
    //                   <span role="rowheader">
    //                     <Mini letter={letter} />
    //                   </span>
    //                   <span
    //                     data-slot="bar-track"
    //                     role="cell"
    //                     aria-label={`${moduleCount(letter, "#")} ink, ${moduleCount(letter, "+")} shade`}
    //                   >
    //                     <span
    //                       data-slot="bar"
    //                       data-tone="ink"
    //                       style={{ width: `${(moduleCount(letter, "#") / maxModules) * 100}%` }}
    //                     />
    //                     <span
    //                       data-slot="bar"
    //                       data-tone="shade"
    //                       style={{ width: `${(moduleCount(letter, "+") / maxModules) * 100}%` }}
    //                     />
    //                   </span>
    //                   <span data-anno>
    //                     {moduleCount(letter, "#")}+{moduleCount(letter, "+")}
    //                   </span>
    //                 </div>
    //               )}
    //             </For>
    //           </div>
    //         </Figure>
    //
    //         <Figure
    //           index={2}
    //           title="Ink coverage"
    //           note="Share of the 4 × 7 cell that is ink. Never more than 54%, never less than 39%."
    //           wide
    //         >
    //           <div data-slot="numerals">
    //             <For each={letters}>
    //               {(letter) => (
    //                 <div>
    //                   <span data-slot="numeral">{percent(coverage(letter))}</span>
    //                   <span data-anno>{letter}</span>
    //                 </div>
    //               )}
    //             </For>
    // // ... (truncated 175 lines)
}
pub fn Kerning() {
    // const [pair, setPair] = createSignal<[Letter, Letter]>(["o", "d"])
    //   return (
    //     <Plate id="kerning" tone="ink" lead={fontContent.kerning.lead} aside="GPOS · kern · 0 entries">
    //       <div data-slot="kerning">
    //         <div data-slot="kern-table" role="grid" aria-label="Kerning pairs">
    //           <div role="row">
    //             <span />
    //             <For each={letters}>
    //               {(letter) => (
    //                 <span role="columnheader" data-anno>
    //                   {letter}
    //                 </span>
    //               )}
    //             </For>
    //           </div>
    //           <For each={letters}>
    //             {(a) => (
    //               <div role="row">
    //                 <span role="rowheader" data-anno>
    //                   {a}
    //                 </span>
    //                 <For each={letters}>
    //                   {(b) => (
    //                     <button
    //                       type="button"
    //                       role="gridcell"
    //                       aria-label={`${a}${b}: 0 units`}
    //                       aria-selected={pair()[0] === a && pair()[1] === b}
    //                       onPointerEnter={() => setPair([a, b])}
    //                       onFocus={() => setPair([a, b])}
    //                       onClick={() => setPair([a, b])}
    //                     >
    //                       0
    //                     </button>
    //                   )}
    //                 </For>
    //               </div>
    //             )}
    //           </For>
    //         </div>
    //         <div data-slot="kern-pair">
    //           <Word text={`${pair()[0]}${pair()[1]}`} label={`The pair ${pair()[0]}${pair()[1]}`} />
    //           <div data-slot="kern-gap" aria-hidden="true">
    //             <span>120</span>
    //           </div>
    //           <p data-anno>
    //             {glyphNames[pair()[0]]} + {glyphNames[pair()[1]]} · adjustment 0 · gap 120u
    //           </p>
    //         </div>
    //         <div data-slot="kern-total" aria-hidden="true">
    //           <div>
    //             <span data-slot="numeral" data-size="xxl">
    //               36
    //             </span>
    //             <span data-anno>pairs</span>
    //           </div>
    //           <div>
    //             <span data-slot="numeral" data-size="xxl">
    //               0
    //             </span>
    // // ... (truncated 6 lines)
}
pub fn Performance() {
    // let root: HTMLDivElement | undefined
    //   const visible = useVisible(() => root, "0px")
    //   const [result, setResult] = createSignal<{ glyphs: number; ms: number }>()
    //   const [running, setRunning] = createSignal(false)
    //
    //   const benchmark = () => {
    //     setRunning(true)
    //     // Draw every glyph as a Path2D into a canvas, many times over, and time it.
    //     requestAnimationFrame(() => {
    //       const canvas = document.createElement("canvas")
    //       canvas.width = 480
    //       canvas.height = 420
    //       const context = canvas.getContext("2d")!
    //       const paths = letters.map((letter) => ({
    //         ink: new Path2D(glyphs[letter].ink),
    //         shade: new Path2D(glyphs[letter].shadow),
    //       }))
    //       const count = 12000
    //       const start = window.performance.now()
    //       for (let index = 0; index < count; index++) {
    //         const path = paths[index % 6]
    //         context.setTransform(1, 0, 0, 1, (index % 20) * 24, (Math.floor(index / 20) % 10) * 42)
    //         context.fillStyle = "#cecece"
    //         context.fill(path.shade)
    //         context.fillStyle = "#141414"
    //         context.fill(path.ink)
    //       }
    //       context.getImageData(0, 0, 1, 1)
    //       setResult({ glyphs: count, ms: window.performance.now() - start })
    //       setRunning(false)
    //     })
    //   }
    //
    //   onMount(() => {
    //     // Run once, the first time the plate is on screen.
    //     const observer = new IntersectionObserver(([entry]) => {
    //       if (!entry.isIntersecting) return
    //       observer.disconnect()
    //       benchmark()
    //     })
    //     if (root) observer.observe(root)
    //   })
    //
    //   const stats = [
    //     { value: number(performance.otf), unit: "bytes", label: "Romacode.otf" },
    //     { value: number(performance.brotli), unit: "bytes", label: "Brotli" },
    //     { value: number(performance.gzip), unit: "bytes", label: "Gzip" },
    //     { value: String(performance.glyphs), unit: "glyphs", label: "Including .notdef, .null and space" },
    //     { value: number(performance.codePoints), unit: "code points", label: "Mapped to six letters" },
    //     { value: "0", unit: "hints", label: "Every edge is on the grid" },
    //     { value: "0", unit: "curves", label: "Only H and V segments" },
    //     {
    //       value: String(letters.reduce((sum, letter) => sum + contours(letter).flat().length, 0)),
    //       unit: "points",
    //       label: "All six outlines",
    //     },
    //   ]
    //
    //   return (
    //     <Plate
    // // ... (truncated 91 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const topBigram = Object.entries(bigrams).sort((a, b) => b[1] - a[1])[0]
const zeroBigrams = Object.values(bigrams).filter((count) => count === 0).length
const sharedPositions = heatmap.flat().filter((count) => count === 6).length
// Ink inside the x-height plus the white modules there always make the 20 modules of the box.
const counterGroups = [...new Set(letters.map(counterModules))].map((counter) => ({
  counter,
  letters: letters.filter((letter) => counterModules(letter) === counter),
}))

const percent = (value: number) => `${Math.round(value * 100)}%`
const number = (value: number) => value.toLocaleString("en")

/** A small glyph, with the letter as text for screen readers (it heads table rows). */
function Mini(props: { letter: Letter }) {
  return (
    <>
      <svg data-slot="mini" viewBox="0 0 24 42" aria-hidden="true">
        <GlyphShape letter={props.letter} />
      </svg>
      <span data-slot="sr-only">{props.letter}</span>
    </>
  )
}

/** A chart card: a mono figure number and title, the chart, and a one-line reading of it. */
function Figure(props: { index: number; title: string; note: string; wide?: boolean; children: any }) {
  return (
    <figure data-slot="chart" data-wide={props.wide ? "" : undefined}>
      <header data-anno>
        <span>Fig. {String(props.index).padStart(2, "0")}</span>
        <span>{props.title}</span>
      </header>
      {props.children}
      <figcaption>{props.note}</figcaption>
    </figure>
  )
}

/** Plate: the font counted. Bars grow in when the plate scrolls into view. */


/** Plate: the kerning table, 36 pairs of zero. Hover or focus a pair to set it. */


/** Plate: sizes, counts, and a render benchmark measured live in this browser. */"#;

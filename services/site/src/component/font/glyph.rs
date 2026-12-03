//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/font/glyph.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { For, Index, Show, type JSX } from "solid-js"
//   import { glyphs, isLetter, modules, type Letter } from "~/lib/font-content"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum GlyphMode {
    Solid,
    Outline,
    Grid,
    Shade,
    Ink,
}
impl GlyphMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            GlyphMode::Solid => "solid",
            GlyphMode::Outline => "outline",
            GlyphMode::Grid => "grid",
            GlyphMode::Shade => "shade",
            GlyphMode::Ink => "ink",
        }
    }
}
pub fn glyphMarkup(_letter: Letter) {
    // const glyph = glyphs[letter]
    //   return `<svg viewBox="0 0 24 42" xmlns="http://www.w3.org/2000/svg" aria-hidden="true" shape-rendering="crispEdges"><path d="${glyph.shadow}" fill="var(--glyph-shadow)"/><path d="${glyph.ink}" fill="var(--glyph-ink)"/></svg>`
}
pub fn layout(_text: String, _gap___1: String) {
    // const items: { char: string; letter?: Letter; x: number }[] = []
    //   let x = 0
    //   for (const char of text) {
    //     const key = char.toLowerCase()
    //     items.push({ char, letter: isLetter(key) ? key : undefined, x })
    //     x += (char === " " ? 18 : 24) + gap * 6
    //   }
    //   return { items, width: Math.max(0, x - gap * 6) }
}
pub fn GlyphShape(_props: String /* { letter: Letter; mode?: GlyphMode; x?: number } */) {
    // const mode = () => props.mode ?? "solid"
    //   return (
    //     <g transform={props.x ? `translate(${props.x} 0)` : undefined}>
    //       <Show when={mode() === "grid"}>
    //         <Index each={modules[props.letter]}>
    //           {(row, y) => (
    //             <Index each={[...row()]}>
    //               {(cell, x) => (
    //                 <rect
    //                   x={x * 6}
    //                   y={y * 6}
    //                   width="6"
    //                   height="6"
    //                   data-cell={cell() === "#" ? "ink" : cell() === "+" ? "shade" : "empty"}
    //                 />
    //               )}
    //             </Index>
    //           )}
    //         </Index>
    //       </Show>
    //       <Show when={mode() === "solid" || mode() === "shade"}>
    //         <path d={glyphs[props.letter].shadow} data-slot="shadow" />
    //       </Show>
    //       <Show when={mode() === "solid" || mode() === "ink"}>
    //         <path d={glyphs[props.letter].ink} data-slot="ink" />
    //       </Show>
    //       <Show when={mode() === "outline" || mode() === "shade"}>
    //         <path d={glyphs[props.letter].ink} data-slot="outline" vector-effect="non-scaling-stroke" />
    //       </Show>
    //     </g>
    //   )
}
pub fn Word(_props______text__string___label___string___mode___GlyphMode___class___string___style___JSX_CSSProperties__: String) {
    // const shape = () => layout(props.text)
    //   return (
    //     <svg
    //       data-component="font-word"
    //       class={props.class}
    //       viewBox={`0 0 ${shape().width} 42`}
    //       style={{ "--cols": shape().width / 6, ...props.style }}
    //       role={props.label ? "img" : undefined}
    //       aria-label={props.label}
    //       aria-hidden={props.label ? undefined : "true"}
    //       shape-rendering="crispEdges"
    //     >
    //       <For each={shape().items}>
    //         {(item) => (
    //           <Show
    //             when={item.letter}
    //             fallback={
    //               <Show when={item.char !== " "}>
    //                 <rect
    //                   data-slot="ghost"
    //                   x={item.x + 0.5}
    //                   y="6.5"
    //                   width="23"
    //                   height="29"
    //                   vector-effect="non-scaling-stroke"
    //                 />
    //               </Show>
    //             }
    //           >
    //             {(letter) => <GlyphShape letter={letter()} mode={props.mode} x={item.x} />}
    //           </Show>
    //         )}
    //       </For>
    //     </svg>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** One glyph's SVG as a string, for the hero's hand-built letters. */


/**
 * Where each character of `text` sits, in cell units. Letters are 24 wide plus `gap` modules (one
 * by default); a space is three modules plus the gap.
 */


/** One glyph's content in cell units, drawn in `mode`. */


/**
 * A word set in the font as one SVG. Its CSS sets `--m`, the module size in pixels; the SVG is
 * `--cols` modules wide and seven high, so whole-pixel modules keep every edge crisp. Characters
 * outside the six letters show as an empty cell. Without `label` the word is decorative.
 */"#;

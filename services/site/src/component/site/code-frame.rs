//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/code-frame.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { useI18n } from "~/context/i18n"
//   import { createEffect, createSignal, For, onCleanup, Show, type JSX } from "solid-js"
//   import { FileTypeIcon } from "./file-type-icon"
//   import type { DocsVariantKey } from "./settings"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn CodeFrame(_props______variant__DocsVariantKey___kind___file_____terminal_____code_____tree_____usage_____response_____config____label___string_______The_file_whose_icon_leads_a_file_s_label__when_the_label_says_more_than_its_path___theme_json__excerpt__________file___string_______The_text_to_copy__leading______prompts_are_dropped__No_copy_button_without_it_______copy___string_______A_different_terminal_mark__for_the_icon_options_in_the_code_gallery_______icon____window_____prompt_____titlebar________The_block_s_language__which_the_funnel_reports_with_a_copy__data_funnel_method________method___string___children__JSX_Element__: String) {
    // return (
    //     <div data-component="code-frame" data-variant={props.variant} data-kind={props.kind} data-icon={props.icon}>
    //       <div data-slot="code-head">
    //         <span data-slot="code-label">
    //           <Show when={props.kind === "file" && (props.file ?? props.label)}>
    //             {(path) => <FileTypeIcon path={path()} />}
    //           </Show>
    //           {props.label}
    //         </span>
    //         <Show when={props.copy}>{(text) => <CopyButton text={text()} method={props.method} />}</Show>
    //       </div>
    //       {props.children}
    //     </div>
    //   )
}
pub fn CopyButton(_props: String /* { text: string; slot?: "code-copy" | "copy"; method?: string } */) {
    // const i18n = useI18n()
    //   const [state, setState] = createSignal<"idle" | "copied" | "failed">("idle")
    //   let timer: ReturnType<typeof setTimeout> | undefined
    //   onCleanup(() => clearTimeout(timer))
    //   const show = (next: "copied" | "failed") => {
    //     setState(next)
    //     clearTimeout(timer)
    //     timer = setTimeout(() => setState("idle"), 1500)
    //   }
    //   const text = () => props.text.replace(/^\$ /gm, "")
    //   const copy = () => {
    //     const write = navigator.clipboard?.writeText(text())
    //     if (!write) return show("failed")
    //     write.then(
    //       () => show("copied"),
    //       () => show("failed"),
    //     )
    //   }
    //   return (
    //     <>
    //       <button
    //         type="button"
    //         data-slot={props.slot ?? "code-copy"}
    //         data-state={state()}
    //         data-funnel-copy="snippet"
    //         data-funnel-method={props.method}
    //         data-code={text()}
    //         aria-label={i18n.t("site.code.copy")}
    //         onClick={copy}
    //       >
    //         <span data-slot="copy-labels" aria-hidden="true">
    //           <span data-label="idle">{i18n.t("site.action.copy")}</span>
    //           <span data-label="copied">{i18n.t("site.action.copied")}</span>
    //           <span data-label="failed">{i18n.t("site.code.failed")}</span>
    //         </span>
    //       </button>
    //       <span data-slot="sr-only" aria-live="polite">
    //         {state() === "copied" ? i18n.t("site.code.copied") : state() === "failed" ? i18n.t("site.code.failedHint") : ""}
    //       </span>
    //     </>
    //   )
}
pub fn CodeCollapse(_props______style____marker_____fade_____bar____visible__JSX_Element___hidden__JSX_Element___count__number__: String) {
    // const [open, setOpen] = createSignal(false)
    //   let folded: HTMLDivElement | undefined
    //   createEffect(() => {
    //     if (!folded) return
    //     if (open()) folded.removeAttribute("hidden")
    //     else folded.setAttribute("hidden", "until-found")
    //   })
    //   const style = () => props.style ?? "marker"
    //   const name = () => (open() ? `Show fewer lines, hide ${props.count}` : `Show ${props.count} more lines`)
    //   return (
    //     <div data-slot="code-collapse" data-style={style()} data-open={open() ? "" : undefined}>
    //       <div data-slot="collapse-visible">{props.visible}</div>
    //       <div
    //         data-slot="collapse-folded"
    //         ref={(el) => {
    //           folded = el
    //           el.setAttribute("hidden", "until-found")
    //           el.addEventListener("beforematch", () => setOpen(true))
    //         }}
    //       >
    //         {props.hidden}
    //       </div>
    //       <button
    //         type="button"
    //         data-slot="code-expand"
    //         aria-expanded={open()}
    //         aria-label={name()}
    //         onClick={() => setOpen(!open())}
    //       >
    //         <Show when={style() === "marker"} fallback={open() ? "Show fewer lines" : `Show ${props.count} more lines`}>
    //           <span data-slot="expand-mark" aria-hidden="true">
    //             ⋯
    //           </span>
    //           {open() ? "Show fewer lines" : `${props.count} more lines`}
    //         </Show>
    //       </button>
    //     </div>
    //   )
}
pub fn CodeLines(_props______lines__string_____mark___number_____focus___number_____plain___boolean___start___number__: String) {
    // return (
    //     <pre data-component="code-lines" data-plain={props.plain ? "" : undefined}>
    //       <For each={props.lines}>
    //         {(line, index) => {
    //           const n = (props.start ?? 1) + index()
    //           return (
    //             <code
    //               data-line={n}
    //               data-mark={props.mark?.includes(n) ? "" : undefined}
    //               data-dim={props.focus && !props.focus.includes(n) ? "" : undefined}
    //             >
    //               {line || " "}
    //               {"\n"}
    //             </code>
    //           )
    //         }}
    //       </For>
    //     </pre>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The frame around a docs code block: a header row with a label (a file name, a terminal mark,
 * "Files", "Usage") and a copy button that's always visible. It only shows with a component's
 * "Vercel square" option (docs-variants.css); the other options keep their own look, so the frame
 * folds away (display: contents) and its header hides.
 */


/**
 * Copy with visible feedback, text only: "Copy" turns to "Copied" for 1.5s (or "Failed" when the
 * clipboard refuses), and a polite live region says what happened. The three labels share one
 * right-aligned grid cell, so the button keeps the longest label's width and the text's right edge
 * never moves. Pages that never hydrate (the docs) copy `data-code` from a delegated listener and
 * set `data-state` themselves (src/docs/client.ts).
 */


/**
 * Lines with the rest folded away. The folded lines stay in the page (hidden="until-found"), so
 * find in page reaches them and opens the block; Copy always copies everything.
 * "marker" (the default, chosen 5 Nov 2026) is a plain "⋯ 8 more lines" row in the gutter where the
 * lines are, GitHub style, that turns to "Show fewer lines" at the end of the revealed range.
 * "fade" and "bar" are the older options, kept for comparison in the gallery.
 */


/** Numbered lines for the gallery (marks, focus dimming, a start number, no gutter when plain). */"#;

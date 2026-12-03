//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/legal-print.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createContext, createSignal, For, Match, onMount, Show, Switch, useContext } from "solid-js"
//   import { Dynamic } from "solid-js/web"
//   import { encode } from "uqr"
//   import { config } from "~/config"
//   import { legalDate, legalVersions, published, type LegalDocumentContent, type LegalNode } from "~/lib/legal"
//   import { modules, type Letter } from "~/lib/font-content"
//   import {
//   import type { legalPrintStyles } from "./settings"
//   import { coverPatternMarkup } from "~/lib/legal/cover-pattern"
//   import type { PatternParams } from "~/lib/legal/pattern"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type LegalPrintStyle = String /* (typeof legalPrintStyles)[number] */; // original: type LegalPrintStyle = (typeof legalPrintStyles)[number]
pub const LegalReferences_SOURCE: &str = r#"createContext<Map<string, number>>()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn useLegalReference(_href: String) {
    // const references = useContext(LegalReferences)
    //   return href ? references?.get(absolute(href)) : undefined
}
pub fn legalReferences(_body: Vec<LegalNode>, _route: String /* (path: string) => string */) {
    // const hrefs = body.flatMap(function walk(node): string[] {
    //     if (typeof node === "string" || !published(node)) return []
    //     const [tag, attributes, ...children] = node
    //     const href = attributes.href
    //     const own = tag === "a" && href && !href.startsWith("#") && !href.startsWith("mailto:") ? [href] : []
    //     return [...own, ...children.flatMap(walk)]
    //   })
    //   const unique = [...new Set(hrefs.map((href) => absolute(href.startsWith("/") ? route(href) : href)))]
    //   return new Map(unique.map((href, index) => [href, index + 1]))
}
pub type Facts = String /* ReturnType<typeof facts> */; // original: type Facts = ReturnType<typeof facts>
pub const legalPrintFacts_SOURCE: &str = r#"facts"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn LegalPrint(_props______style__LegalPrintStyle___document__LegalDocumentContent___sections____id__string__title__string_______references__Map_string__number____part___cover_____colophon________The_architect_style_s_layout__a_concept__or_the_one_saved_in_the_layout_editor________layout___ArchitectLayout_______The_architect_style_s_dividers_inside_the_document_______divider___Divider_______The_case_of_the_mono_labels__sentence_case__or_capitals_______labelCase____sentence_____upper________The_architect_cover_s_field_pattern__lib_legal_cover_pattern_ts___none_draws_the_layout_s_grid_______pattern___Partial_PatternParams________Which_pattern_it_is__for_the_pre_paint_script__a_Settings_id__or__custom__from__pattern________patternId___string__: String) {
    // const info = () => facts(props.document, props.sections)
    //   // The running footer sits under its rule by the fonts' measurements, taken once they load.
    //   const metrics = useRowMetrics(() => running.valueSize, running.row)
    //   const rules = () =>
    //     props.style === "architect" && props.layout
    //       ? architectRules(props.layout, info(), props.divider ?? "solid", metrics())
    //       : pageRules(props.style, info())
    //   return (
    //     <Show when={props.style !== "current"}>
    //       <Show
    //         when={props.part === "cover"}
    //         fallback={
    //           <Colophon style={props.style} info={info()} references={props.references} labelCase={props.labelCase} />
    //         }
    //       >
    //         <style>{rules()}</style>
    //         <div
    //           lang="en"
    //           data-component="legal-print-cover"
    //           data-legal-print={props.style}
    //           data-architect-cover={props.style === "architect" ? "" : undefined}
    //           data-label-case={props.labelCase ?? "sentence"}
    //           data-pattern={props.patternId}
    //           aria-hidden="true"
    //         >
    //           <Switch>
    //             <Match when={props.style === "exhibit"}>
    //               <Exhibit info={info()} />
    //             </Match>
    //             <Match when={props.style === "architect"}>
    //               <Show when={props.layout}>
    //                 {(layout) => <ArchitectCover info={info()} layout={layout()} pattern={props.pattern} />}
    //               </Show>
    //             </Match>
    //             <Match when={props.style === "letterhead"}>
    //               <Letterhead info={info()} />
    //             </Match>
    //             <Match when={props.style === "modular"}>
    //               <Modular info={info()} />
    //             </Match>
    //             <Match when={props.style === "swiss"}>
    //               <Swiss info={info()} />
    //             </Match>
    //           </Switch>
    //         </div>
    //       </Show>
    //     </Show>
    //   )
    // }
    //
    // /** Corner display words, a centred justified column, a hairline cross and a dot matrix. * /
    // function Exhibit(props: { info: Facts }) {
    //   const half = () => Math.ceil(props.info.words.length / 2)
    //   return (
    //     <>
    //       <div data-slot="rule-v" data-at="center" />
    //       <div data-slot="rule-v" data-at="left" />
    //       <div data-slot="rule-v" data-at="right" />
    //       <div data-slot="rule-h" data-at="upper" />
    //       <div data-slot="rule-h" data-at="lower" />
    // // ... (truncated 40 lines)
}
// (translation of export `ArchitectCover` fell back to source preservation: ';')
pub const ARCHITECTCOVER_ORIGINAL: &str = r#"export function ArchitectCover(props: {
  info: Facts
  layout: ArchitectLayout
  onText?: (key: TextKey, value: string) => void
  /** A field pattern in place of the layout's square grid, as inline vector SVG on the sheet. */
  pattern?: Partial<PatternParams>
}) {
  const text = (key: TextKey) => label(props.layout, key)
  const Editable = (field: { key: TextKey;"#;
// Original TypeScript signature (returns RowMetrics).
pub fn measureRow(_size: f64, _row: f64) {
    // const context = document.createElement("canvas").getContext("2d")!
    //   const px = (pt: number) => (pt * 96) / 72
    //   const mm = (value: number) => (value * 25.4) / 96
    //   const box = (row * 96) / 25.4
    //   const baseline = (font: string) => {
    //     context.font = font
    //     const metrics = context.measureText("H")
    //     return {
    //       baseline:
    //         (box - metrics.fontBoundingBoxAscent - metrics.fontBoundingBoxDescent) / 2 + metrics.fontBoundingBoxAscent,
    //       cap: metrics.actualBoundingBoxAscent,
    //     }
    //   }
    //   const sans = baseline(`${px(size)}px Inter`)
    //   const mono = baseline(`${px(size * 1.05)}px "OpenMono", "OpenMono Menlo", monospace`)
    //   return { baseline: mm(sans.baseline), cap: mm(sans.cap), shift: mm(sans.baseline - mono.baseline) }
}
pub fn useRowMetrics(_size: String /* () => number */, _row: f64) {
    // const [ready, setReady] = createSignal(false)
    //   onMount(() => void document.fonts.ready.then(() => setReady(true)))
    //   return () => (ready() ? measureRow(size(), row) : defaultMetrics(size(), row))
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/*
 * The designed print versions of a legal document (Settings › Legal print, or ?print=<style>).
 * Every style but "current" prints a cover sheet, then the document on a page system of its own:
 * running heads and page numbers in @page margin boxes, numbered sections in a meta column, links
 * as numbered references, and a colophon with the references and contacts at the end. The
 * elements here only print; the screen never shows them.
 */

const wordmark = "/brand/files/romacode-wordmark-light.svg"
const logo = "/brand/files/romacode-logo-light.svg"
const entity = "Anomaly Innovations, Inc."
const address = ["2443 Fillmore St #380-6343", "San Francisco, CA 94115", "United States"]
const contact = "help@anoma.ly"

/** The numbered references for the links in the document text, by href. */
/** The reference number a link prints with, or undefined (anchors, mail, outside a print style). */


/** One key per address: site paths become full URLs, so a path and its full URL share a number. */
const absolute = (href: string) => (href.startsWith("/") ? `${config.baseUrl}${href}` : href)

/** Every link in the text that leaves the page, numbered in reading order, each address once. */


/** What a cover and the page heads say about a document. */
function facts(document: LegalDocumentContent, sections: { title: string }[]) {
  const latest = legalVersions(document.path)[0]
  const slug = document.path.split("/").pop() ?? ""
  const code = slug
    .split("-")
    .map((part) => part[0])
    .join("")
    .slice(0, 4)
    .toUpperCase()
  const month = latest ? latest.date.slice(0, 7).replace("-", ".") : "DRAFT"
  return {
    title: document.title,
    words: document.title.split(" "),
    effective: document.effective.replace(/^Effective date:\s*/, ""),
    status: document.draft ? "Pending legal review" : "In effect",
    version: latest ? latest.sha.slice(0, 7) : "draft",
    changed: latest ? legalDate(latest.date) : "Not published",
    reference: `OC-LEG-${code}-${month}`,
    url: `${config.baseUrl}${document.path}`,
    host: `github.com/reddata997327/romacode${document.path}`,
    sections: sections.map((section, index) => ({ number: index + 1, title: section.title })),
    description: document.description,
  }
}

/** What the cover and the page heads say about a document (exported for the layout editor). */
/** The cover sheet, the colophon and the page rules for the chosen print style. */
Event) => props.onText?.(field.key, (event.currentTarget as HTMLElement).textContent ?? "")}
    >
      {text(field.key)}
    </Dynamic>
  )
  const cover = () => props.layout.cover
  // The grid stays clear of the blocks; the logo keeps two strokes (half its width) of clear space.
  const cutouts = () => [
    {
      ...cover().logo,
      x: cover().logo.x - cover().logo.w / 2,
      y: cover().logo.y - cover().logo.w / 2,
      w: cover().logo.w * 2,
      h: cover().logo.h + cover().logo.w,
    },
    cover().title,
    cover().form,
  ]
  const field = () => cover().field
  // The form's rules are SVG (exact weight in print), set from where the text sits in each row: its
  // baseline on the whole CSS pixel Chromium paints it on (rows and the block's top are whole pixels).
  const measured = useRowMetrics(() => cover().form.size, formRow)
  const metrics = () => ({ ...measured(), baseline: wholePixels(measured().baseline) })
  const rows = 6
  return (
    <>
      <Show
        when={props.pattern}
        fallback={
          <svg
            data-architect-part="field"
            preserveAspectRatio="xMidYMin slice"
            viewBox={`${field().x} ${field().y} ${field().w} ${field().h}`}
            aria-hidden="true"
            innerHTML={fieldSvg(field(), cutouts())}
          />
        }
      >
        {(pattern) => (
          <For each={["a4", "letter"] as const}>
            {(sheet) => (
              <svg
                data-architect-part="pattern"
                data-sheet={sheet}
                viewBox="0 0 210 297"
                aria-hidden="true"
                innerHTML={coverPatternMarkup(pattern(), sheet)}
              />
            )}
          </For>
        )}
      </Show>
      {/* One small logo: 4:5, above the 16 × 20px minimum; the interior pages repeat it here. */}
      <img data-architect-part="logo" src={logoImage(cover().logo).source} alt="Romacode" />
      <div data-architect-part="title">
        <Editable key="kicker" as="p" />
        <div data-slot="cover-title">{props.info.title}</div>
      </div>
      <dl data-architect-part="form">
        <div>
          <Editable key="project" as="dt" />
          <Editable key="projectValue" as="dd" />
        </div>
        <div>
          <Editable key="number" as="dt" />
          <dd>{props.info.reference}</dd>
        </div>
        <div>
          <Editable key="name" as="dt" />
          <dd>{props.info.title}</dd>
        </div>
        <div>
          <Editable key="date" as="dt" />
          <dd>{props.info.effective}</dd>
        </div>
        <div>
          <Editable key="versionLabel" as="dt" />
          <dd>{props.info.version}</dd>
        </div>
        <div>
          <Editable key="sections" as="dt" />
          <dd>{props.info.sections.length}</dd>
        </div>
        <svg
          data-slot="rules"
          viewBox={`0 0 ${cover().form.w} ${rows * formRow + formRow}`}
          aria-hidden="true"
          innerHTML={rulesSvg(rows, formRow, cover().form.w, metrics())}
        />
      </dl>
    </>
  )
}

/** The architect style's page rules, from its layout and the running footer's measurements. */
function architectRules(layout: ArchitectLayout, info: Facts, divider: Divider, metrics?: RowMetrics) {
  return architectCss(
    layout,
    {
      title: info.title,
      reference: `${info.reference} · ${info.version}`,
      page: `counter(page, decimal-leading-zero) " of " counter(pages)`,
      metrics: metrics ?? defaultMetrics(running.valueSize, running.row),
    },
    divider,
  )"#;

//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/legal.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Link, Meta, Title } from "@solidjs/meta"
//   import { useSearchParams } from "@solidjs/router"
//   import { createEffect, createSignal, For, on, onCleanup, onMount, Show } from "solid-js"
//   import { Dynamic } from "solid-js/web"
//   import { config } from "~/config"
//   import { LocaleLinks } from "~/component/locale-links"
//   import { ShareMeta } from "~/component/share-meta"
//   import { ogImage } from "~/lib/og"
//   import { breadcrumbData, JsonLd } from "~/component/structured-data"
//   import { useI18n } from "~/context/i18n"
//   import { sentenceGap } from "~/i18n/rich"
//   import type { MarkdownContext } from "~/lib/markdown"
//   import { useLanguage } from "~/context/language"
//   import {
//   import { legalSummaries } from "~/lib/legal/summaries"
//   import { analyticsChoice } from "./analytics-choice"
//   import { CheckIcon, Chevron, CopyIcon, DownloadIcon, ExternalArrow, NewTab } from "./icons"
//   import { copySelection } from "~/lib/clipboard"
//   import { architectLabelCases, architectRules, legalHistoryViews, legalPrintStyles, siteSettings } from "./settings"
//   import { resolvePattern } from "~/lib/legal/cover-pattern"
//   import { LegalPrint, LegalReferences, legalReferences, useLegalReference } from "./legal-print"
//   import printStylesheet from "./legal-print.css?url"
//   import {
//   import { ContentsMenu, HeadingLink, OnThisPage, SectionHeading, slug } from "./on-this-page"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn LegalDocument(_props: String /* { document: LegalDocumentContent } */) {
    // const i18n = useI18n()
    //   const language = useLanguage()
    //   const [params] = useSearchParams<{
    //     historyView?: string
    //     print?: string
    //     cover?: string
    //     interior?: string
    //     rule?: string
    //     labels?: string
    //     pattern?: string
    //     layout?: string
    //     autoprint?: string
    //   }>()
    //   const reviewParams = ["historyView", "print", "cover", "interior", "rule", "labels", "pattern", "layout"] as const
    //   // Settings › Legal print, or ?print=<style> for previews and PDFs.
    //   const printStyle = () => legalPrintStyles.find((item) => item === params.print) ?? siteSettings.legalPrintStyle
    //   const references = legalReferences(props.document.body, language.route)
    //   // The architect style's layout: ?cover= / ?interior= (previews), else the layout saved in the
    //   // layout editor, else the concepts in Settings.
    //   const [customLayout, setCustomLayout] = createSignal<ArchitectLayout>()
    //   const architect = () => {
    //     const cover = coverConcepts.find((item) => item === params.cover)
    //     const interior = interiorConcepts.find((item) => item === params.interior)
    //     if (!cover && !interior && params.layout !== "concept" && customLayout()) return customLayout()
    //     return architectLayout(cover ?? siteSettings.architectCover, interior ?? siteSettings.architectInterior)
    //   }
    //   // The architect style's dividers: ?rule= (previews), else Settings › Architect dividers.
    //   const divider = () => architectRules.find((item) => item === params.rule) ?? siteSettings.architectRule
    //   // The architect style's label case: ?labels= (previews), else Settings › Architect labels.
    //   // The architect cover's pattern: ?pattern= (an id, or a playground state as JSON), else Settings › Architect pattern.
    //   const pattern = () => {
    //     const chosen = resolvePattern(params.pattern) ?? resolvePattern(siteSettings.architectPattern)
    //     return chosen === "grid" ? undefined : chosen
    //   }
    //   const labelCase = () => architectLabelCases.find((item) => item === params.labels) ?? siteSettings.architectLabelCase
    //   const markdown = useMarkdown(props.document.path, (context) => legalMarkdown(props.document, context))
    //   const versions = legalVersions(props.document.path)
    //   const summary = legalSummaries[props.document.path]
    //   const sections = legalSections(props.document.body)
    //   const changed = legalTextChanged(props.document)
    //   const view = () => legalHistoryViews.find((item) => item === params.historyView) ?? siteSettings.legalHistoryView
    //   // Inline: the panel is expanded. Tabs, toggle and contents: History replaces the text. Drawer: open.
    //   const [historyOpen, setHistoryOpen] = createSignal(false)
    //   const swaps = () => view() === "tabs" || view() === "toggle" || view() === "contents"
    //   const showingHistory = () => historyOpen() && swaps()
    //   let drawer: HTMLDialogElement | undefined
    //   let hero: HTMLElement | undefined
    //   let tabs: HTMLDivElement | undefined
    //
    //   /**
    //    * Switches History in or out without moving the page. With the tab bar pinned, the page scrolls
    //    * so the bar stays pinned and the new view starts at its top under it
}
pub fn LegalText(_props: String /* { nodes: LegalNode[] } */) {
    // return <For each={props.nodes}>{(node) => <LegalBody node={node} />}</For>
}
pub fn LegalHub(_props______documents__LegalDocumentContent_____markdown___context__MarkdownContext_____string__: String) {
    // const i18n = useI18n()
    //   const language = useLanguage()
    //   const markdown = useMarkdown("/legal", props.markdown)
    //   const title = "Romacode | Privacy policy, terms and legal updates"
    //   const description =
    //     "Every Romacode legal document in one place, including the Privacy Policy and the Terms of Use, with their dates, version history and a feed of changes."
    //   const style = () => siteSettings.legalHubStyle
    //   // Group headings only help a longer list: they show once more than one group has documents and
    //   // there are more than three, so two documents read as one plain list.
    //   const groups = legalGroups
    //     .map((group) => ({
    //       title: group.title,
    //       documents: props.documents.filter((document) => group.paths.includes(document.path)),
    //     }))
    //     .filter((group) => group.documents.length > 0)
    //   const grouped = () => style() === "grouped" && groups.length > 1 && props.documents.length > 3
    //   const Item = (props: { document: LegalDocumentContent }) => {
    //     const changed = legalTextChanged(props.document)
    //     return (
    //       <li>
    //         <a href={language.route(props.document.path)}>
    //           <Show when={style() === "tiles"}>
    //             <DocumentGlyph />
    //           </Show>
    //           <span data-slot="title">{props.document.title}</span>
    //           <span data-slot="description">{props.document.description}</span>
    //           <span data-slot="dates">
    //             <span>{props.document.effective}</span>
    //             <Show when={changed}>
    //               {(version) => (
    //                 <>
    //                   <span data-slot="separator"> · </span>
    //                   <span>Text last changed {legalDate(version().date)}</span>
    //                 </>
    //               )}
    //             </Show>
    //           </span>
    //           <Show when={style() === "rows" || style() === "grouped"}>
    //             <span data-slot="arrow" aria-hidden="true">
    //               →
    //             </span>
    //           </Show>
    //         </a>
    //       </li>
    //     )
    //   }
    //
    //   const List = (props: { documents: LegalDocumentContent[] }) => (
    //     <ul
    //       data-component="legal-list"
    //       data-style={style()}
    //       data-hover={siteSettings.legalRowHover}
    //       data-design="legalHubStyle legalRowHover"
    //     >
    //       <For each={props.documents}>{(document) => <Item document={document} />}</For>
    //     </ul>
    //   )
    //
    //   return (
    //     <Site page="legal-hub" markdown={markdown}>
    // // ... (truncated 51 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const feed = "/legal/feed.xml"
const feedTitle = "Romacode legal updates"

/**
 * A legal document in the docs-style layout: the document in the center and a right sidebar with
 * every legal document and the document's sections. Above the text: the dates, History, Save as
 * PDF and a plain-language summary. Settings › Legal history (or `?historyView=` for review links)
 * picks where History shows: inline above the text, or in place of it (tabs, a toggle, the Contents
 * rail), or in a side drawer. The static pages drive the same markup from src/client/islands/legal.ts.
 */
 otherwise it stays put.
   * The other swapped views start at their top, under the title.
   */
  const showHistory = (open: boolean) => {
    if (open === historyOpen()) return
    const pinned = tabs ? pinnedScroll(tabs) : undefined
    setHistoryOpen(open)
    if (pinned !== undefined) return window.scrollTo({ top: pinned, behavior: "instant" })
    if (!tabs && swaps() && hero && hero.getBoundingClientRect().bottom < 0) window.scrollTo({ top: 0 })
  }

  // Every view but inline puts #history in the address (no navigation), so History is linkable and Back returns.
  const openHistory = (open: boolean) => {
    if (open === historyOpen()) return
    showHistory(open)
    if (view() === "inline") return
    if (open) window.history.pushState(window.history.state, "", "#history")
    if (!open && inHistory(location.hash))
      window.history.pushState(window.history.state, "", location.pathname + location.search)
  }

  onMount(() => {
    setCustomLayout(savedLayout())
    const reload = (event: StorageEvent) => event.key === layoutKey && setCustomLayout(savedLayout())
    window.addEventListener("storage", reload)
    onCleanup(() => window.removeEventListener("storage", reload))
    // "Print preview" in the layout editor opens the page with ?autoprint=1.
    if (params.autoprint === "1") void document.fonts.ready.then(() => setTimeout(() => window.print(), 800))
    // History's own anchors (#history, a version, what changed) keep it open: a Contents link to a
    // version is a fragment navigation, which fires popstate too.
    setHistoryOpen(inHistory(location.hash))
    const sync = () => showHistory(inHistory(location.hash))
    window.addEventListener("popstate", sync)
    onCleanup(() => {
      window.removeEventListener("popstate", sync)
    })
  })

  // The drawer is a modal dialog: Esc, the backdrop and focus all come with it.
  createEffect(() => {
    // Read before the early return, so the effect tracks them even while the drawer isn't rendered yet.
    const open = historyOpen() && view() === "drawer"
    if (!drawer) return
    if (open && !drawer.open) drawer.showModal()
    if (!open && drawer.open) drawer.close()
  })

  // The toggle crossfades the view it swaps in.
  createEffect(
    on(
      showingHistory,
      () => {
        if (view() !== "toggle" || window.matchMedia("(prefers-reduced-motion: reduce)").matches) return
        document
          .querySelector<HTMLElement>(
            "[data-slot='history-view']:not([hidden]), [data-component='legal-body']:not([hidden])",
          )
          ?.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 180, easing: "ease-out" })
      },
      { defer: true },
    ),
  )

  // In a swapped History, Contents lists the history; "contents" also switches from the rail.
  const historyItems = [
    ...(versions[0] && !versions[0].first ? [{ id: "history-changes", title: "What changed" }] : []),
    ...versions.map((version) => ({ id: `version-${version.sha.slice(0, 7)}`, title: legalDate(version.date) })),
  ]
  // Created once: Site reads its aside more than once, and a fresh element each time breaks hydration.
  // A static page (src/static) has History's list ready in a template, for its script to swap in.
  const aside =
    sections.length > 1 || versions.length > 0 ? (
      <div data-component="legal-rail" data-design="legalHistoryView" lang="en" dir="ltr">
        <Show when={showingHistory()} fallback={sections.length > 1 ? <OnThisPage items={sections} /> : undefined}>
          <OnThisPage items={historyItems} />
        </Show>
        <Show when={staticRender() && versions.length > 0}>
          <template data-slot="history-contents">
            <OnThisPage items={historyItems} />
          </template>
        </Show>
      </div>
    ) : undefined
  // The print cover and colophon (legal-print.tsx) are large and only print: a static page leaves
  // them to its script, which renders them on the way to printing (src/client/islands/legal.ts),
  // unless a print or review link asks for them.
  const print = !staticRender() || reviewParams.some((key) => params[key]) || !!params.autoprint

  const history = (back?: boolean) => (
    <LegalHistory document={props.document} onBack={back ? () => openHistory(false) : undefined} />
  )

  return (
    <Site page="legal-document" aside={aside} markdown={markdown}>
      <Show when={print}>
        <LegalPrint
          style={printStyle()}
          part="cover"
          layout={architect()}
          divider={divider()}
          labelCase={labelCase()}
          pattern={pattern()}
          patternId={params.pattern ? "custom" : siteSettings.architectPattern}
          document={props.document}
          sections={sections}
          references={references}
        />
      </Show>
      <Title>{props.document.metaTitle}</Title>
      <ShareMeta
        title={props.document.metaTitle}
        description={props.document.description}
        image={ogImage(props.document.path)}
        englishOnly
      />
      <LocaleLinks path={props.document.path} englishOnly />
      <Meta name="description" content={props.document.description} />
      {/* Drafts, and the review and print links (History views, print styles, layouts). */}
      <Show when={props.document.draft || reviewParams.some((key) => params[key])}>
        <Meta name="robots" content="noindex, nofollow" />
      </Show"#;

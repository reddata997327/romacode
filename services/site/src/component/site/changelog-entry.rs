//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/changelog-entry.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Key } from "~/i18n"
//   import { Marked } from "./marked"
//   import "./changelog-entry.css"
//   import { For, Match, Show, Switch, createEffect, createSignal, onCleanup, onMount } from "solid-js"
//   import { Dynamic } from "solid-js/web"
//   import { config } from "~/config"
//   import { useI18n } from "~/context/i18n"
//   import { useLanguage } from "~/context/language"
//   import { inlineKey } from "~/lib/direction"
//   import {
//   import { CarouselArrows } from "./carousel-arrows"
//   import { carouselDrag, revealChosenFilter, timelineRail } from "./changelog-motion"
//   import { Chevron, ExternalArrow, NewTab } from "./icons"
//   import { Inline, ReleaseItem } from "./release"
//   import { prefersReducedMotion } from "./media"
//   import {
//   import { SettingsSelect, type SettingsSectionID } from "./site"
//   import { SiteMenu } from "./site-menu"
//   import { staticRender } from "~/lib/static-render"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn formatDay(_date: String, _locale: String) {
    // return new Date(`${date}T00:00:00Z`).toLocaleDateString(locale, {
    //     year: "numeric",
    //     month: "short",
    //     day: "numeric",
    //     timeZone: "UTC",
    //   })
}
pub fn entryPath(_entry: ChangelogEntry, _hash: String) {
    // return `/changelog/${entry.releases[0].tag}${hash ? `#${hash}` : ""}`
}
pub fn ChangelogUnavailable() {
    // const i18n = useI18n()
    //   return (
    //     <p data-slot="lead">
    //       {i18n.t("changelog.unavailable")}{" "}
    //       <a href={`${config.github.repoUrl}/releases`} target="_blank" rel="noopener noreferrer">
    //         {i18n.t("changelog.viewReleases")}
    //         <ExternalArrow />
    //       </a>
    //     </p>
    //   )
}
pub fn ChangelogSettings(_props: String /* { section: SettingsSectionID } */) {
    // return (
    //     <Show when={props.section === "other"}>
    //       <SettingsSelect
    //         label="Changelog sticky"
    //         options={toggles}
    //         value={siteSettings.changelogSticky}
    //         onChange={(value) => setSiteSetting("changelogSticky", value)}
    //       />
    //       <SettingsSelect
    //         label="Changelog marker"
    //         options={changelogMarkers}
    //         value={siteSettings.changelogMarker}
    //         onChange={(value) => setSiteSetting("changelogMarker", value)}
    //       />
    //       <SettingsSelect
    //         label="Changelog title"
    //         options={changelogTitles}
    //         value={siteSettings.changelogTitle}
    //         onChange={(value) => setSiteSetting("changelogTitle", value)}
    //       />
    //       <SettingsSelect
    //         label="Changelog title size"
    //         options={changelogTitleSizes}
    //         value={siteSettings.changelogTitleSize}
    //         onChange={(value) => setSiteSetting("changelogTitleSize", value)}
    //       />
    //       <SettingsSelect
    //         label="Changelog carousel"
    //         options={changelogCarousels}
    //         value={siteSettings.changelogCarousel}
    //         onChange={(value) => setSiteSetting("changelogCarousel", value)}
    //       />
    //       <SettingsSelect
    //         label="Changelog filters"
    //         options={changelogFilters}
    //         value={siteSettings.changelogFilters}
    //         onChange={(value) => setSiteSetting("changelogFilters", value)}
    //       />
    //     </Show>
    //   )
}
pub fn ChangelogToolbar(_props: String /* { view: ChangelogView } */) {
    // const i18n = useI18n()
    //   const language = useLanguage()
    //   const href = (filter: string[]) => language.route(`/changelog${changelogQuery({ filter })}`)
    //   const toggle = (key: string) =>
    //     props.view.filter.includes(key) ? props.view.filter.filter((item) => item !== key) : [...props.view.filter, key]
    //   let nav!: HTMLElement
    //   onMount(() => revealChosenFilter(nav))
    //   return (
    //     <div
    //       data-component="changelog-toolbar"
    //       data-filters={siteSettings.changelogFilters === "all headings" ? "headings" : "areas"}
    //       data-design="changelogFilters"
    //     >
    //       <nav ref={nav} data-slot="filter" aria-label={i18n.t("changelog.filter.label")}>
    //         <a href={href([])} aria-current={props.view.filter.length === 0 ? "true" : undefined}>
    //           {i18n.t("changelog.filter.all")}
    //         </a>
    //         <For each={siteSettings.changelogFilters === "all headings" ? props.view.headings : props.view.areas}>
    //           {(area) => (
    //             <a href={href(toggle(area.key))} aria-current={props.view.filter.includes(area.key) ? "true" : undefined}>
    //               {area.key in areaNames ? i18n.t(areaNames[area.key as keyof typeof areaNames]) : area.label}
    //             </a>
    //           )}
    //         </For>
    //       </nav>
    //       <ChangelogSubscribe filter={props.view.filter} />
    //     </div>
    //   )
}
pub fn ChangelogPages(_props: String /* { view: ChangelogView } */) {
    // const i18n = useI18n()
    //   const language = useLanguage()
    //   const href = (page: number) => language.route(`/changelog${changelogQuery({ page, filter: props.view.filter })}`)
    //   return (
    //     <Show when={props.view.pages > 1}>
    //       <nav data-component="changelog-pages" aria-label={i18n.t("changelog.pages.label")}>
    //         <Show when={props.view.page > 1}>
    //           <a href={href(props.view.page - 1)} rel="prev">
    //             <span data-slot="arrow-back">←</span> {i18n.t("changelog.pages.newer")}
    //           </a>
    //         </Show>
    //         <span data-slot="position">
    //           {i18n.t("changelog.pages.position", { page: props.view.page, pages: props.view.pages })}
    //         </span>
    //         <Show when={props.view.page < props.view.pages}>
    //           <a href={href(props.view.page + 1)} rel="next">
    //             {i18n.t("changelog.pages.older")} <span data-slot="arrow-forward">→</span>
    //           </a>
    //         </Show>
    //       </nav>
    //     </Show>
    //   )
}
pub fn ChangelogTimeline(_props______entries__ChangelogEntry_________The_entry_titles__heading_level__1_on_an_entry_s_own_page__2_on_the_changelog_page__3_under_a_page_section_s_h2_______level__1___2___3_______Lists_longer_than_this_collapse__or__with__more___link_to_the_entry_s_page_for_the_rest: String) {
    // const language = useLanguage()
    //   let list!: HTMLOListElement
    //
    //   onMount(() => onCleanup(timelineRail(list)))
    //
    //   return (
    //     <ol
    //       ref={list}
    //       data-component="changelog-timeline"
    //       data-sticky={siteSettings.changelogSticky === "on" ? "" : undefined}
    //       data-marker={siteSettings.changelogMarker === "progress" ? "progress" : "active"}
    //       data-title={siteSettings.changelogTitle}
    //       data-title-size={siteSettings.changelogTitleSize.replace(" · ", "-")}
    //       data-design="changelogSticky changelogMarker changelogTitle changelogTitleSize changelogCarousel"
    //     >
    //       <For each={props.entries}>
    //         {(entry, index) => {
    //           // The date shows once per day: later entries from the same day only show their version.
    //           const sameDay = () => index() > 0 && props.entries[index() - 1]?.date === entry.date
    //           return (
    //             <li id={entry.releases[0].tag}>
    //               {/* Every release in the entry is a target, in this page's form (v2.2.5) and the old
    //                   changelog's (v2-2-5), so links to either land here. * /}
    //               <For each={entry.releases}>
    //                 {(release, position) => (
    //                   <>
    //                     <Show when={position() > 0}>
    //                       <span id={release.tag} data-slot="anchor" />
    //                     </Show>
    //                     <span id={release.tag.replaceAll(".", "-")} data-slot="anchor" />
    //                   </>
    //                 )}
    //               </For>
    //               <header>
    //                 <span data-slot="marker" aria-hidden="true" />
    //                 <time dateTime={entry.date} data-same-day={sameDay() ? "" : undefined}>
    //                   {formatDay(entry.date, language.tag(language.locale()))}
    //                 </time>
    //                 <a data-slot="version" href={language.route(entryPath(entry))}>
    //                   {entry.releases[0].tag}
    //                   <Show when={entry.releases.length > 1}>
    //                     <span data-slot="more-versions"> +{entry.releases.length - 1}</span>
    //                   </Show>
    //                 </a>
    //               </header>
    //               <EntryBody
    //                 entry={entry}
    //                 level={props.level}
    //                 media={entryMedia(entry)}
    //                 limit={props.limit}
    //                 more={props.more ? language.route(entryPath(entry)) : undefined}
    //                 defer={props.defer ? language.route(entryPath(entry)) : undefined}
    //               />
    //             </li>
    //           )
    //         }}
    //       </For>
    //     </ol>
    //   )
}
pub fn CopyLink(_props: String /* { href: string } */) {
    // const i18n = useI18n()
    //   const [copied, setCopied] = createSignal(false)
    //   let timer: ReturnType<typeof setTimeout> | undefined
    //   onCleanup(() => clearTimeout(timer))
    //   return (
    //     <button
    //       type="button"
    //       data-slot="copy-link"
    //       onClick={() => {
    //         void navigator.clipboard.writeText(new URL(props.href, location.origin).href).then(() => {
    //           setCopied(true)
    //           clearTimeout(timer)
    //           timer = setTimeout(() => setCopied(false), 2000)
    //         })
    //       }}
    //     >
    //       <span aria-live="polite">{copied() ? i18n.t("changelog.share.copied") : i18n.t("changelog.share.copy")}</span>
    //     </button>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** A changelog day as the site shows it, in UTC so it matches the day releases are grouped by. */


/** An entry's page, `/changelog/<newest tag>`; `hash` adds an anchor on it. */


/** A heading's id: the entry's tag and the title, so links to one feature stay unique across the page. */
function sectionId(entry: ChangelogEntry, title: string) {
  const slug = title
    .toLowerCase()
    .replace(/`/g, "")
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "")
  return `${entry.releases[0].tag}-${slug}`
}

/** What the changelog shows when GitHub's releases could not be loaded and none were cached. */


/** The Settings › Other row for pages with a changelog. */


/**
 * The changelog's tools under the page title: the area filter (links, so a filter is a URL you can
 * share, and works before the page's code loads) and the Subscribe menu. By default the filter is
 * the product areas, in one row that scrolls sideways on a phone; Settings › Changelog filters
 * "all headings" shows a chip for every section heading instead.
 */


/** Subscribe: the RSS feed (with the current filter), watching releases on GitHub, and X. */
function ChangelogSubscribe(props: { filter: string[] }) {
  const i18n = useI18n()
  const language = useLanguage()
  return (
    <div data-slot="subscribe">
      <SiteMenu
        label={i18n.t("changelog.subscribe")}
        align="end"
        trigger={
          <>
            {i18n.t("changelog.subscribe")}
            <Chevron />
          </>
        }
        items={[
          {
            label: i18n.t("changelog.subscribe.rss"),
            href: language.route(`/changelog.xml${changelogQuery({ filter: props.filter })}`),
            external: true,
          },
          { label: i18n.t("changelog.subscribe.github"), href: `${config.github.repoUrl}/releases`, external: true },
          { label: i18n.t("changelog.subscribe.x"), href: config.social.twitter, external: true },
        ]}
      />
    </div>
  )
}

/** Links to the newer and older pages of the changelog, keeping its filter. */


/**
 * The changelog as a vertical timeline. A rail runs down the first column with a square marker,
 * the date (once per day) and the version per entry. With Changelog marker set to "active square",
 * only the entry being read (the one whose date is stuck at the top) has a filled marker; with
 * "progress", a line fills the rail down to the reading line and every marker it passes stays
 * filled. The title and notes sit in the second and third columns. With Changelog sticky on, an
 * entry's marker, date and version stay in view until the next entry pushes them off.
 */


/** One slide: an image or video from the release notes. */
type Slide = ChangelogMedia & { poster?: string }

/**
 * An entry's media: the images and videos in its release notes. With none, the entry has no media
 * slot at all. /dev/components previews the carousel with sample media.
 */
function entryMedia(entry: ChangelogEntry): Slide[] | undefined {
  return entry.media.length > 0 ? entry.media : undefined
}

/**
 * An entry's media: one 16:9 slot, a carousel when it holds more than one slide. Settings ›
 * Changelog carousel picks how it shows that: bars under it (each a 24px target), plus a count,
 * arrows, the next slide peeking in, or a bar that fills while the slides advance on their own
 * (paused on hover, focus and off screen; never with reduced motion). The arrow keys step through
 * the slides from the bars. Each slide is labelled with its text alternative. The static pages drive
 * the same markup from src/client/islands/changelog.ts: change both together.
 */
function EntryCarousel(props: { slides: Slide[]; title: string }) {
  const i18n = useI18n()
  const [index, setIndex] = createSignal(0)
  const [visible, setVisible] = createSignal(false)
  const [held, setHeld] = createSignal(false)
  // How far a drag has moved the track from the current slide, in pixels.
  const [drag, setDrag] = createSignal(0)
  const [dragging, setDragging] = createSignal(false)
  const count = () => props.slides.length
  const current = () => Math.min(index(), count() - 1)
  const go = (next: number) => setIndex((next + count()) % count())
  const label = (slide: Slide) => slide.alt || `${i18n.t("changelog.media.video")}: ${props.title}`
  let figure!: HTMLElement
  let viewport!: HTMLDivElement
  let track!: HTMLDivElement
  let bars: HTMLDivElement | undefined

  onMount(() => {
    const observer = new IntersectionObserver(([entry]) => setVisible(entry.isIntersecting))
    observer.observe(figure)
    const stop = carouselDrag(viewport, track, {
      count,
      index: current,
      go: setIndex,
      drag: (offset, on) => {
        setDrag(offset)
        setDragging(on)
      },
    })
    onCleanup(() => {
      observer.disconnect()
      stop()
    })
  })

  // Stops the product pages' arrow-key navigation too, which skips handled events.
  const keys = (event: KeyboardEvent) => {
    const key = inlineKey(event)
    if (key !== "ArrowLeft" && key !== "ArrowRight") return
    event.preventDefault()
    go(current() + (key === "ArrowRight" ? 1 : -1))
    bars?.querySelectorAll("button")[current()]?.focus()
  }

  return (
    <figure
      ref={figure}
      data-slot="media"
      role={count() > 1 ? "region" : undefined}
      aria-roledescription={count() > 1 ? "carousel" : undefined}
      aria-label={`${i18n.t("changelog.media.label")}: ${props.title}`}
      data-carousel={siteSettings.changelogCarousel}
      data-paused={held() || dragging() || !visible() ? "" : undefined}
      data-draggable={count() > 1 ? "" : undefined}
      data-dragging={dragging() ? "" : undefined}
      onPointerEnter={() => setHeld(true)}
      onPointerLeave={() => setHeld(false)}
      onFocusIn={() => setHeld(true)}
      onFocusOut={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget as Node | null)) setHeld(false)
      }}
    >
      <div ref={viewport} data-slot="viewp"#;

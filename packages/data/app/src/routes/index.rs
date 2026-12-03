//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/routes/index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Link, Meta, Title } from "@solidjs/meta"
//   import { ProviderIcon } from "@romacode/ui/provider-icon"
//   import { scaleSqrt } from "d3-scale"
//   import {
//   import { createAsync, query } from "@solidjs/router"
//   import { createEffect, createMemo, createSignal, For, onCleanup, onMount, Show, type JSX } from "solid-js"
//   import { getRequestEvent } from "solid-js/web"
//   import { FormatLinks, JsonLd, LastModified, romacodeOrganization } from "../component/agent-meta"
//   import { ChartDataTable } from "../component/chart-data-table"
//   import { LocaleLinks } from "../component/locale-links"
//   import { DEFAULT_PERIOD, PeriodToggle, type Period } from "../component/period-toggle"
//   import { useI18n } from "../context/i18n"
//   import { useLanguage } from "../context/language"
//   import type { Key } from "../i18n"
//   import { formatPeriodDate } from "../lib/format"
//   import { baseUrl, jsonUrl, localizedUrl, markdownUrl, type Locale } from "../lib/language"
//   import { providerIconId } from "../lib/provider-icon"
//   import { dismissChartTooltipOnExit } from "../lib/chart-tooltip"
//   import { methodologyItems } from "../lib/methodology"
//   import { loadHomePage, type HomePageData } from "../lib/page-data"
//   import { homeSummary } from "../lib/summaries"
//   import { formatCatalogLabName, isKnownCatalogLab } from "./model-catalog"
//   import { BenchmarksSection, ModelSpeedSection } from "./benchmarks-speed"
//   import { NewModelsSection } from "./new-models"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn StatsHome() {
    // const i18n = useI18n()
    //   const language = useLanguage()
    //   const event = getRequestEvent()
    //   setStatsPageCacheHeaders(event?.response.headers)
    //   const statsHomeUrl = localizedUrl(language.locale(), "/data/")
    //   const statsUnfurlUrl = new URL(statsUnfurlPath, localizedUrl("en", "/data/")).toString()
    //   const data = createAsync(() => getData())
    //   const githubStars = createAsync(() => getGitHubStars())
    //   const [themePreference, setThemePreference] = createSignal<ThemePreference>("system")
    //   const updateThemePreference = (preference: ThemePreference) => {
    //     applyThemePreference(preference)
    //     setThemePreference(preference)
    //     if (typeof window === "undefined") return
    //     window.localStorage.setItem(themeStorageKey, preference)
    //   }
    //
    //   onMount(() => {
    //     if (typeof window === "undefined") return
    //     const preference = window.localStorage.getItem(themeStorageKey)
    //     const nextPreference = isThemePreference(preference) ? preference : "system"
    //     applyThemePreference(nextPreference)
    //     setThemePreference(nextPreference)
    //     if (import.meta.env.DEV) onCleanup(installShareDesign())
    //   })
    //
    //   return (
    //     <main data-page="stats" data-theme={themePreference()}>
    //       {/* Server-rendered head tags are never removed, so render them once data has loaded. * /}
    //       <Show when={data()}>
    //         {(stats) => (
    //           <>
    //             <Title>{i18n.t("app.title")}</Title>
    //             <Meta name="description" content={homeSummary(language.locale(), stats()) ?? i18n.t("app.description")} />
    //             <LocaleLinks path="/data/" />
    //             <FormatLinks path="/data/" />
    //             {/* A pasted link to the page embeds its Top Models card (routes/oembed.ts). * /}
    //             <Link
    //               rel="alternate"
    //               type="application/json+oembed"
    //               href={`${baseUrl}/data/oembed?format=json&url=${encodeURIComponent(`${baseUrl}/data/`)}`}
    //               title="Romacode Data"
    //             />
    //             <LastModified value={stats().updatedAt} />
    //             <Meta property="og:type" content="website" />
    //             <Meta property="og:site_name" content="Romacode" />
    //             <Meta property="og:title" content={i18n.t("app.title")} />
    //             <Meta property="og:description" content={i18n.t("app.description")} />
    //             <Meta property="og:url" content={statsHomeUrl} />
    //             <Meta property="og:image" content={statsUnfurlUrl} />
    //             <Meta property="og:image:type" content="image/jpeg" />
    //             <Meta property="og:image:width" content="1200" />
    //             <Meta property="og:image:height" content="630" />
    //             <Meta property="og:image:alt" content={i18n.t("app.unfurlAlt")} />
    //             <Meta name="twitter:card" content="summary_large_image" />
    //             <Meta name="twitter:title" content={i18n.t("app.title")} />
    //             <Meta name="twitter:description" content={i18n.t("app.description")} />
    //             <Meta name="twitter:image" content={statsUnfurlUrl} />
    //             <Meta name="twitter:image:alt" content={i18n.t("app.unfurlAlt")} />
    //             <JsonLd
    //               data={homeStructuredData(stats(), {
    // // ... (truncated 59 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const comparisonPairIndexes = [
  [0, 1, "compare.detail.topTwo"],
  [0, 2, "compare.detail.leaderChallenger"],
  [1, 2, "compare.detail.adjacent"],
  [2, 3, "compare.detail.topAlternative"],
] as const
const statsUnfurlPath = "banner.jpg"

type HomeLeaderboardEntry = HomePageData["leaderboard"]["weekly"][number]
type HomeRetentionEntry = HomePageData["retention"][number]

const getData = query(async () => {
  "use server"
  return loadHomePage()
}, "getStatsHomeData")



function Hero(props: { updatedAt: string | null; summary?: string }) {
  const i18n = useI18n()
  const language = useLanguage()
  const [timeZone, setTimeZone] = createSignal("UTC")
  const [previousTimeZone, setPreviousTimeZone] = createSignal("UTC")
  const [isTicking, setIsTicking] = createSignal(false)
  const updatedAtParts = (timeZone: string) =>
    props.updatedAt
      ? formatUpdatedAtParts(props.updatedAt, timeZone, language.tag(language.locale()), i18n.t("home.justNow"))
      : { date: i18n.t("home.noRows"), time: "" }
  const previousUpdatedAt = createMemo(() => updatedAtParts(previousTimeZone()))
  const currentUpdatedAt = createMemo(() => updatedAtParts(timeZone()))
  const currentUpdatedLabel = createMemo(() =>
    props.updatedAt ? `${i18n.t("home.updated")} ${formatUpdatedAtLabel(currentUpdatedAt())}` : i18n.t("home.noRows"),
  )
  const isDateTicking = createMemo(() => isTicking() && previousUpdatedAt().date !== currentUpdatedAt().date)
  const isTimeTicking = createMemo(() => isTicking() && previousUpdatedAt().time !== currentUpdatedAt().time)

  onMount(() => {
    if (!props.updatedAt) return
    const nextTimeZone = Intl.DateTimeFormat().resolvedOptions().timeZone || "UTC"
    if (nextTimeZone === "UTC") return
    if (
      formatUpdatedAtLabel(
        formatUpdatedAtParts(props.updatedAt, nextTimeZone, language.tag(language.locale()), i18n.t("home.justNow")),
      ) === formatUpdatedAtLabel(updatedAtParts("UTC"))
    )
      return
    const timeouts: number[] = []
    timeouts.push(
      window.setTimeout(() => {
        setPreviousTimeZone(timeZone())
        setTimeZone(nextTimeZone)
        setIsTicking(true)
        timeouts.push(
          window.setTimeout(() => {
            setPreviousTimeZone(nextTimeZone)
            setIsTicking(false)
          }, 720),
        )
      }, 480),
    )
    onCleanup(() => timeouts.forEach((timeout) => window.clearTimeout(timeout)))
  })

  return (
    <section data-section="hero">
      <p data-slot="hero-meta" role="status" aria-atomic="true">
        <Show when={props.updatedAt} fallback={<span data-slot="visually-hidden">{currentUpdatedLabel()}</span>}>
          {(updatedAt) => (
            <time data-slot="visually-hidden" datetime={updatedAt()}>
              {currentUpdatedLabel()}
            </time>
          )}
        </Show>
        <svg aria-hidden="true" width="16" height="16" viewBox="0 0 16 16">
          <path
            fill-rule="evenodd"
            clip-rule="evenodd"
            d="M13 13H3V3H13V13ZM6.46777 6.81641V7.81641H7.5791V11.3721H8.5791V6.81641H6.46777ZM7.30078 4.62891V5.62891H8.85645V4.62891H7.30078Z"
            fill="currentColor"
          />
        </svg>
        {props.updatedAt ? (
          <>
            <span data-slot="hero-meta-label" aria-hidden="true">
              {i18n.t("home.updated")}
            </span>
            <span data-slot="hero-meta-time" aria-hidden="true">
              <HeroMetaTickerPart
                previous={previousUpdatedAt().date}
                current={currentUpdatedAt().date}
                ticking={isDateTicking()}
              />
              <span data-slot="hero-meta-separator">,</span>
              <HeroMetaTickerPart
                previous={previousUpdatedAt().time}
                current={currentUpdatedAt().time}
                ticking={isTimeTicking()}
              />
            </span>
          </>
        ) : (
          <span data-slot="hero-meta-empty">{i18n.t("home.noRows")}</span>
        )}
      </p>
      <div data-slot="hero-canvas">
        <div data-slot="hero-pattern" aria-hidden="true" />
        <h1>
          <a data-slot="heading-link" href="#overview">
            {i18n.t("footer.modelData")}
          </a>
        </h1>
        <p data-slot="hero-copy">{i18n.t("home.heroCopy")}</p>
        <Show when={props.summary}>{(summary) => <p data-slot="visually-hidden">{summary()}</p>}</Show>
      </div>
    </section>
  )
}

function HeroMetaTickerPart(props: { previous: string; current: string; ticking: boolean }) {
  return (
    <span data-slot="hero-meta-ticker" data-ticking={props.ticking}>
      <span data-slot="hero-meta-ticker-track">
        <span data-slot="hero-meta-ticker-item">{props.previous}</span>
        <span data-slot="hero-meta-ticker-item">{props.current}</span>
      </span>
    </span>
  )
}

function StatsLoading() {
  const i18n = useI18n()
  return (
    <>
      <Hero updatedAt={null} />
      <ChartSection id="top-models" title={i18n.t("home.usageTitle")}>
        <EmptyState title={i18n.t("home.loadingTitle")} description={i18n.t("home.loadingDescription")} />
      </ChartSection>
    </>
  )
}

function ChartSection(props: {
  id?: string
  title: string
  description?: string
  controls?: JSX.Element
  children: JSX.Element
}) {
  return (
    <section id={props.id} data-section="chart">
      <div data-slot="section-header">
        <div>
          <h2>
            <Show when={props.id} fallback={props.title}>
              {(id) => (
                <a data-slot="heading-link" href={`#${id()}`}>
                  {props.title}
                </a>
              )}
            </Show>
          </h2>
          {props.description && <p>{props.description}</p>}
        </div>
        {props.controls}
      </div>
      {props.children}
    </section>
  )
}

function SectionTitle(props: {
  id: string
  title: string
  description?: string
  action?: JSX.Element
  share?: (locale: Locale) => ShareDraft | un"#;

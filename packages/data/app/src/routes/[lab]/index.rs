//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/routes/[lab]/index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Meta, Title } from "@solidjs/meta"
//   import { ProviderIcon } from "@romacode/ui/provider-icon"
//   import {
//   import { createAsync, query, useParams } from "@solidjs/router"
//   import { createMemo, createSignal, createUniqueId, For, onMount, Show, type JSX } from "solid-js"
//   import { getRequestEvent } from "solid-js/web"
//   import { breadcrumbList, FormatLinks, JsonLd, LastModified } from "../../component/agent-meta"
//   import { ChartDataTable } from "../../component/chart-data-table"
//   import { DEFAULT_PERIOD, PeriodToggle } from "../../component/period-toggle"
//   import { LocaleLinks } from "../../component/locale-links"
//   import { NotFoundMeta } from "../../component/not-found-meta"
//   import { useI18n } from "../../context/i18n"
//   import { useLanguage } from "../../context/language"
//   import { dismissChartTooltipOnExit } from "../../lib/chart-tooltip"
//   import { formatPeriodDate, fromFirstUsage } from "../../lib/format"
//   import { providerIconId } from "../../lib/provider-icon"
//   import { localizedUrl } from "../../lib/language"
//   import { loadLabPage, type LabPageData } from "../../lib/page-data"
//   import { labOgCard, ogImageAlt, ogImageUrl } from "../../og/card-data"
//   import { labSummary } from "../../lib/summaries"
//   import {
//   import { SectionHeading } from "../section-heading"
//   import { setStatsPageCacheHeaders } from "../stats-cache"
//   import { ComparisonCardsSection, modelRefFromCatalog, uniqueComparisonPairs } from "../compare-cards"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn StatsLab() {
    // const i18n = useI18n()
    //   const language = useLanguage()
    //   const event = getRequestEvent()
    //   setStatsPageCacheHeaders(event?.response.headers)
    //   const params = useParams()
    //   const labParam = createMemo(() => params.lab ?? "")
    //   const page = createAsync(() => getLabPageData(labParam()))
    //   const lab = createMemo(() => page()?.lab)
    //   const stats = createMemo(() => page()?.stats)
    //   const modelPaths = createMemo(() => page()?.modelPaths ?? {})
    //   const githubStars = createAsync(() => getGitHubStars())
    //   const [themePreference, setThemePreference] = createSignal<ThemePreference>("system")
    //   const labName = createMemo(() => lab()?.name ?? formatCatalogLabName(labParam()))
    //   const labTitle = createMemo(() => i18n.t("lab.title", { lab: labName() }))
    //   const labDescription = createMemo(() => i18n.t("lab.description", { lab: labName() }))
    //   const labMetaDescription = createMemo(() => {
    //     const data = page()
    //     return (data && labSummary(language.locale(), data)) ?? labDescription()
    //   })
    //   const labPath = createMemo(() => `/data/${lab()?.id ?? labParam()}`)
    //   const labUrl = createMemo(() => localizedUrl(language.locale(), labPath()))
    //   const ogCard = createMemo(() => {
    //     const data = page()
    //     return data && labOgCard(data)
    //   })
    //   const labHeaderLinks = createMemo<readonly HeaderLink[]>(() => [
    //     { href: "#overview", label: i18n.t("nav.overview") },
    //     { href: "#usage", label: i18n.t("nav.usage") },
    //     { href: "#models", label: i18n.t("nav.models") },
    //   ])
    //   const labFooterLinks = createMemo<readonly HeaderLink[]>(() => [
    //     { href: import.meta.env.BASE_URL, label: i18n.t("nav.dataHome") },
    //     { href: `${import.meta.env.BASE_URL}#top-models`, label: i18n.t("nav.topModels") },
    //     { href: `${import.meta.env.BASE_URL}#market-share`, label: i18n.t("nav.marketShare") },
    //     { href: `${import.meta.env.BASE_URL}#geo-breakdown`, label: i18n.t("nav.geoBreakdown") },
    //     { href: `${import.meta.env.BASE_URL}#methodology`, label: i18n.t("methodology.title") },
    //   ])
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
    //   })
    //
    //   return (
    //     <main data-page="stats" data-theme={themePreference()}>
    //       {/* Server-rendered head tags are never removed, so render them once data has loaded. * /}
    //       <Show when={page()}>
    //         <Title>{labTitle()}</Title>
    //         <Meta name="description" content={labMetaDescription()} />
    //         <Show when={lab()} fallback={<NotFoundMeta unavailable={page()?.labs.length === 0} />}>
    //           {(data) => (
    // // ... (truncated 105 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type RelatedCatalogLab = LabPageData["labs"][number]

const getLabPageData = query(async (labParam: string) => {
  "use server"
  return loadLabPage(labParam)
}, "getStatsLabPageData")

type LabModelTooltipState = {
  model: ModelCatalogEntry
  placement: "left" | "right"
  usage: LabUsageModelEntry | undefined
  x: number
  y: number
}

 labs: RelatedCatalogLab[] }) {
  const i18n = useI18n()
  const labName = () => formatCatalogLabName(props.lab)
  return (
    <section id="overview" data-section="lab-hero">
      <LabHeroBreadcrumb label={labName()} labs={props.labs} />
      <LabHeroTitleRow label={labName()} />
      <p data-slot="lab-hero-state">{i18n.t("lab.notFound")}</p>
    </section>
  )
}

function LabHero(props: { lab: ModelCatalogLab; labs: RelatedCatalogLab[] }) {
  return (
    <section id="overview" data-section="lab-hero">
      <LabHeroBreadcrumb label={props.lab.name} labs={props.labs} />
      <LabHeroTitleRow icon={props.lab.id} label={props.lab.name} />
    </section>
  )
}

function LabHeroBreadcrumb(props: { label: string; labs?: RelatedCatalogLab[] }) {
  const language = useLanguage()
  const labs = () => props.labs ?? []
  const current = () => labs().find((lab) => lab.name === props.label)
  return (
    <nav data-component="lab-hero-breadcrumb" aria-label="Data breadcrumb">
      <a data-slot="lab-hero-crumb" href={language.route(import.meta.env.BASE_URL)}>
        Data
      </a>
      <span data-slot="lab-hero-separator">/</span>
      <Show
        when={labs().length > 0}
        fallback={
          <span data-slot="lab-hero-crumb" data-current="true" aria-current="page">
            <span>{props.label}</span>
            <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
              <path d="M5 6.5L8 9.5L11 6.5" fill="none" stroke="currentColor" />
            </svg>
          </span>
        }
      >
        <BreadcrumbSelect
          ariaLabel="Choose a lab"
          current
          label={props.label}
          options={labs().map((lab) => ({
            href: language.route(`${import.meta.env.BASE_URL}${lab.id}`),
            label: lab.name,
            value: lab.id,
          }))}
          value={current()?.id ?? ""}
          variant="lab"
        />
      </Show>
    </nav>
  )
}

function LabHeroTitleRow(props: { icon?: string; label: string }) {
  return (
    <div data-slot="lab-hero-title-row">
      <span data-slot="lab-hero-avatar" data-empty={props.icon ? undefined : "true"}>
        <Show when={props.icon}>{(icon) => <ProviderIcon aria-hidden="true" id={providerIconId(icon())} />}</Show>
      </span>
      <h1>{props.label}</h1>
      <div data-slot="lab-hero-pattern" aria-hidden="true" />
    </div>
  )
}

function LabOverview(props: { lab: ModelCatalogLab; data: StatsLabData | null }) {
  const i18n = useI18n()
  const language = useLanguage()
  const featuredModels = createMemo(() => props.lab.models.slice(0, 3).map((model) => model.name))
  return (
    <section data-section="lab-overview">
      <div data-slot="lab-overview-copy">
        <ProviderIcon data-slot="lab-overview-watermark" aria-hidden="true" id={providerIconId(props.lab.id)} />
        <p>
          {i18n.t("lab.heroPrefix", { count: props.lab.models.length, lab: props.lab.name })}
          <Show when={featuredModels().length > 0}>
            {" "}
            {i18n.t("lab.heroIncluding", { models: formatList(featuredModels(), language.tag(language.locale())) })}
          </Show>
          . {i18n.t("lab.heroSuffix")}
        </p>
      </div>
      <LabOverviewMetric
        label="Tokens processed"
        value={props.data ? formatTokens(props.data.totals.tokens) : i18n.t("lab.pending")}
      />
      <LabOverviewMetric
        label="Recent usage"
        value={props.data ? formatWholePercent(props.data.tokenShare) : i18n.t("lab.pending")}
      />
    </section>
  )
}

function LabOverviewMetric(props: { label: string; value: string }) {
  return (
    <article data-component="lab-overview-metric">
      <span>{props.label}</span>
      <strong>{props.value}</strong>
    </article>
  )
}

function LabUsageSection(props: { lab: ModelCatalogLab; data: StatsLabData | null }) {
  const i18n = useI18n()
  const activeLineClipId = createUniqueId()
  const activeLineMaskId = createUniqueId()
  const [activeIndex, setActiveIndex] = createSignal<number>()
  const [period, setPeriod] = createSignal(DEFAULT_PERIOD)
  let chartRef: HTMLDivElement | undefined
  dismissChartTooltipOnExit({
    chart: () => chartRef,
    open: () => activeIndex() !== undefined,
    dismiss: () => setActiveIndex(undefined),
  })
  const usage = createMemo(() => (period() === "weekly" ? props.data?.weeklyUsage : props.data?.usage) ?? [])
  const tokenMax = createMemo(() => Math.max(0, ...usage().map((item) => item.tokens)) || 1)
  const userMax = createMemo(() => Math.max(0, ...usage().map((item) => item.users)) || 1)
  const linePoints = createMemo(() =>
    usage().map((point, index) => ({
      point,
      x: usagePointX(index, usage().length),
      y: usageLineY(point.users, userMax()),
    })),
  )
  // The line stops at the last complete bucket; the one still filling in would plunge.
  const userLinePath = createMemo(() => usageLinePath(linePoints().slice(0, -1)))
  const activeLineBreak = createMemo(() => {
    const index = activeIndex()
    if (index === undefined) return undefined
    const points = linePoints()
    if (points.length < 2) return undefined
    return usageColumnBounds(index, points.length)
  })
  const activeLineClip = createMemo(() => {
    const index = activeIndex()
    if (index === undefined) return undefined
    const points = linePoints()
    if (points.length < 2) return undefined
    return usageColumnInnerBounds(index, points.length)
  })
  const monthTicks = createMemo(() => labUsageMonthTicks(usage()))
  const activePoint = createMemo(() => {
    const index = activeIndex()
    if (index === undefined) return undefined
    re"#;

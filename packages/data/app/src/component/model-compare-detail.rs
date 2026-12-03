//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/component/model-compare-detail.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Link, Meta, Title } from "@solidjs/meta"
//   import { ProviderIcon } from "@romacode/ui/provider-icon"
//   import {
//   import { createAsync, query, useParams, useSearchParams } from "@solidjs/router"
//   import { createEffect, createMemo, createSignal, For, onMount, Show } from "solid-js"
//   import { getRequestEvent } from "solid-js/web"
//   import {
//   import { ComparisonRadar } from "../routes/compare-radar"
//   import { setStatsPageCacheHeaders } from "../routes/stats-cache"
//   import {
//   import {
//   import {
//   import { baseUrl } from "../lib/language"
//   import { providerIconId } from "../lib/provider-icon"
//   import { runStatsEffect } from "../stats-runtime"
//   import { breadcrumbList, FormatLinks, JsonLd } from "./agent-meta"
//   import { NotFoundMeta } from "./not-found-meta"
//   import { DEFAULT_PERIOD, PeriodToggle, type Period } from "./period-toggle"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ModelCompareDetailPageProps = String /* {
  first?: { lab: string */; // original: type ModelCompareDetailPageProps = {
  first?: { lab: string
pub fn ModelCompareDetailPage(_props: String /* ModelCompareDetailPageProps = {} */) {
    // const event = getRequestEvent()
    //   setStatsPageCacheHeaders(event?.response.headers)
    //   const params = useParams()
    //   const [searchParams] = useSearchParams<{ add?: string }>()
    //   const firstLabParam = createMemo(() => props.first?.lab ?? params.firstLab ?? "")
    //   const firstModelParam = createMemo(() => props.first?.slug ?? params.firstModel ?? "")
    //   const secondLabParam = createMemo(() => props.second?.lab ?? params.secondLab ?? "")
    //   const secondModelParam = createMemo(() => props.second?.slug ?? params.secondModel ?? "")
    //   const catalogData = createAsync(() => getModelCatalog())
    //   const catalog = createMemo(() => props.catalog ?? catalogData())
    //   const firstCatalog = createMemo(() => resolvedCatalogEntry(catalog(), firstLabParam(), firstModelParam()))
    //   const secondCatalog = createMemo(() => resolvedCatalogEntry(catalog(), secondLabParam(), secondModelParam()))
    //   const modelRequests = createMemo(() => {
    //     const selected: ComparisonModelRequest[] = [
    //       { lab: firstLabParam(), slug: firstModelParam() },
    //       { lab: secondLabParam(), slug: secondModelParam() },
    //       ...parseAdditionalModels(searchParams.add),
    //     ]
    //     return selected
    //       .filter(
    //         (model, index) =>
    //           index < 2 ||
    //           selected.findIndex(
    //             (candidate) => comparisonModelRequestKey(candidate) === comparisonModelRequestKey(model),
    //           ) === index,
    //       )
    //       .slice(0, comparisonModelLimit)
    //   })
    //   const modelSelections = createMemo(() =>
    //     modelRequests().map((model) => ({
    //       ...model,
    //       catalog: resolvedCatalogEntry(catalog(), model.lab, model.slug),
    //     })),
    //   )
    //   const stats = createAsync(() =>
    //     getComparisonData(modelRequests().map((model) => ({ provider: model.lab, model: model.slug }))),
    //   )
    //   const githubStars = createAsync(() => getGitHubStars())
    //   const [themePreference, setThemePreference] = createSignal<ThemePreference>("system")
    //   const [highlightBest, setHighlightBest] = createSignal(true)
    //   const [addingModel, setAddingModel] = createSignal(false)
    //   let comparisonHeadingScroll: HTMLDivElement | undefined
    //   let comparisonBodyScroll: HTMLDivElement | undefined
    //   const models = createMemo(() =>
    //     modelSelections().map((model, index) =>
    //       buildComparisonModel(
    //         model.lab,
    //         model.slug,
    //         model.catalog ?? null,
    //         stats()?.models[index] ?? null,
    //         catalog()?.labs.map((lab) => lab.id) ?? [],
    //       ),
    //     ),
    //   )
    //   const title = createMemo(() => `${models()[0].name} vs ${models()[1].name} - AI Model Comparison`)
    //   const description = createMemo(
    //     () =>
    //       `Compare ${comparisonModelLabel(models()[0])} and ${comparisonModelLabel(models()[1])} on key metrics including benchmarks, price, context length, usage, and model features.`,
    //   )
    //   const canonicalPath = createMemo(() => {
    // // ... (truncated 153 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const compareHeaderLinks: readonly HeaderLink[] = [
  { href: `${import.meta.env.BASE_URL}#top-models`, label: "Top Models" },
  { href: `${import.meta.env.BASE_URL}#leaderboard`, label: "Leaderboard" },
  { href: `${import.meta.env.BASE_URL}#market-share`, label: "Market Share" },
  { href: `${import.meta.env.BASE_URL}#token-cost`, label: "Token Cost" },
  { href: `${import.meta.env.BASE_URL}#session-cost`, label: "Session Cost" },
]
const compareFooterLinks: readonly HeaderLink[] = [
  { href: import.meta.env.BASE_URL, label: "Data Home" },
  { href: `${import.meta.env.BASE_URL}compare`, label: "Model Compare" },
  { href: `${import.meta.env.BASE_URL}#top-models`, label: "Top Models" },
  { href: `${import.meta.env.BASE_URL}#token-cost`, label: "Token Cost" },
  { href: `${import.meta.env.BASE_URL}#methodology`, label: "Methodology" },
]
const heroLabs = [
  { lab: "deepseek", label: "DeepSeek" },
  { lab: "openai", label: "OpenAI" },
  { lab: "anthropic", label: "Anthropic" },
] as const
const usageBarLimit = 60
const comparisonModelLimit = 6

type ComparisonModel = {
  name: string
  lab: string
  labName?: string
  slug: string
  catalog: ModelCatalogEntry | null
  stats: StatsModelComparisonEntry | null
}
type ComparisonDirection = "higher" | "lower"
type ComparisonDetailCell = {
  value: string
  unit?: string
  href?: string
  kind?: "boolean"
  score?: number
  trend?: number
}
type ComparisonDetailRow = {
  label: string
  direction?: ComparisonDirection
  cells: ComparisonDetailCell[]
}
type ComparisonDetailSection = {
  title: string
  badge?: string
  rows: ComparisonDetailRow[]
  usage?: Record<Period, ModelUsagePoint[]>[]
}
type ComparisonModelRequest = {
  lab: string
  slug: string
}

 slug: string }
  second?: { lab: string; slug: string }
  family?: { first: ResolvedComparisonFamily; second: ResolvedComparisonFamily }
  catalog?: ModelCatalog
}

const getComparisonData = query(async (models: StatsModelComparisonInput[]) => {
  "use server"
  return runStatsEffect(getStatsModelsComparisonData(models))
}, "getStatsModelComparisonDetailData")



function ComparisonHero(props: {
  models: readonly ComparisonModel[]
  canAddModel: boolean
  highlightBest: boolean
  onAddModel: () => void
  onHighlightBestChange: () => void
}) {
  return (
    <section id="overview" data-section="compare-detail-hero">
      <nav data-component="compare-home-breadcrumb" aria-label="Breadcrumb">
        <a data-slot="compare-home-crumb" href={import.meta.env.BASE_URL}>
          Data
        </a>
        <span data-slot="compare-home-separator">/</span>
        <a data-slot="compare-home-crumb" href={`${import.meta.env.BASE_URL}compare`}>
          Compare
        </a>
      </nav>
      <div data-slot="compare-detail-hero-grid">
        <h1 aria-label={`Compare ${props.models.map((model) => model.name).join(", ")}`}>
          <span>Compare</span> <HeroModelStack /> <span>AI models</span>
          <span data-slot="visually-hidden">: {props.models.map((model) => model.name).join(" vs ")}</span>
        </h1>
        <div data-slot="compare-detail-actions">
          <button
            type="button"
            data-slot="compare-detail-action"
            data-active={props.highlightBest ? "true" : undefined}
            aria-pressed={props.highlightBest}
            onClick={props.onHighlightBestChange}
          >
            <span data-slot="compare-detail-highlight-icon" aria-hidden="true">
              <i />
              <i />
            </span>
            <span>Highlight best</span>
          </button>
          <button
            type="button"
            data-slot="compare-detail-action"
            disabled={!props.canAddModel}
            aria-haspopup="dialog"
            onClick={props.onAddModel}
          >
            <span data-slot="compare-home-plus" aria-hidden="true">
              +
            </span>
            <span>Add model</span>
          </button>
        </div>
      </div>
      <div data-slot="compare-home-pattern" aria-hidden="true" />
    </section>
  )
}

function HeroModelStack() {
  return (
    <span data-slot="compare-home-avatar-stack" aria-hidden="true">
      <For each={heroLabs}>
        {(lab) => (
          <span data-slot="compare-home-avatar-frame">
            <LabLogo lab={lab.lab} label={lab.label} size="large" />
          </span>
        )}
      </For>
    </span>
  )
}

function ComparisonPairSelector(props: { catalogModels: ModelCatalogEntry[]; models: readonly ComparisonModel[] }) {
  const [activeIndex, setActiveIndex] = createSignal<number>()
  const selectedModels = createMemo(() => props.models.map(comparisonCatalogEntry))
  const activeSelected = createMemo(() => {
    const index = activeIndex()
    if (index === undefined) return undefined
    return selectedModels()[index]
  })
  const blockedIds = createMemo(() =>
    selectedModels()
      .filter((_, index) => index !== activeIndex())
      .map((model) => model.id),
  )
  const navigateToSelection = (index: number, model: ModelCatalogEntry) => {
    if (typeof window === "undefined") return
    window.location.href = comparisonModelsHref(
      selectedModels().map((selected, selectedIndex) => (selectedIndex === index ? model : selected)),
    )
  }

  return (
    <section data-section="compare-detail-selector" aria-label="Selected models">
      <div data-component="compare-detail-selector-grid">
        <div data-slot="compare-detail-selector-spacer" aria-hidden="true" />
        <For each={props.models}>
          {(model, index) => (
            <CompareDetailSelectButton
              model={model}
              label={`Model ${index() + 1}`}
              column={index()}
              last={index() === props.models.length - 1}
              expanded={activeIndex() === index()}
              onOpen={() => setActiveIndex(index())}
            />
          )}
        </For>
      </div>
      <Show when={activeSelected()}>
        {(selected) => (
          <Compa"#;

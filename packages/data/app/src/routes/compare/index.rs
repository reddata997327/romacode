//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/routes/compare/index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Meta, Title } from "@solidjs/meta"
//   import { ProviderIcon } from "@romacode/ui/provider-icon"
//   import { createAsync } from "@solidjs/router"
//   import { createEffect, createMemo, createSignal, For, onMount, Show } from "solid-js"
//   import { getRequestEvent } from "solid-js/web"
//   import { LocaleLinks } from "../../component/locale-links"
//   import { useI18n } from "../../context/i18n"
//   import { useLanguage } from "../../context/language"
//   import { localizedUrl } from "../../lib/language"
//   import { providerIconId } from "../../lib/provider-icon"
//   import { ComparisonCardsSection, comparisonHref, modelRefFromCatalog, type ComparisonPair } from "../compare-cards"
//   import { formatCatalogLabName, getModelCatalog, type ModelCatalogEntry } from "../model-catalog"
//   import { setStatsPageCacheHeaders } from "../stats-cache"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn ModelCompareIndex() {
    // const i18n = useI18n()
    //   const language = useLanguage()
    //   const event = getRequestEvent()
    //   setStatsPageCacheHeaders(event?.response.headers)
    //   const catalog = createAsync(() => getModelCatalog())
    //   const githubStars = createAsync(() => getGitHubStars())
    //   const [themePreference, setThemePreference] = createSignal<ThemePreference>("system")
    //   const compareUrl = createMemo(() => localizedUrl(language.locale(), comparePath))
    //   const statsUnfurlUrl = new URL(statsUnfurlPath, localizedUrl("en", "/data/")).toString()
    //   const models = createMemo(() => catalog()?.models ?? [])
    //   const featuredModels = createMemo(() => models().slice(0, 120))
    //   const categories = createMemo(() => buildComparisonCategories(featuredModels()))
    //   const compareHeaderLinks = createMemo<readonly HeaderLink[]>(() => [
    //     { href: `${import.meta.env.BASE_URL}#top-models`, label: i18n.t("nav.topModels") },
    //     { href: `${import.meta.env.BASE_URL}#leaderboard`, label: i18n.t("nav.leaderboard") },
    //     { href: `${import.meta.env.BASE_URL}#market-share`, label: i18n.t("nav.marketShare") },
    //     { href: `${import.meta.env.BASE_URL}#token-cost`, label: i18n.t("nav.tokenCost") },
    //     { href: `${import.meta.env.BASE_URL}#session-cost`, label: i18n.t("nav.sessionCost") },
    //   ])
    //   const compareFooterLinks = createMemo<readonly HeaderLink[]>(() => [
    //     { href: `${import.meta.env.BASE_URL}#top-models`, label: i18n.t("nav.topModels") },
    //     { href: `${import.meta.env.BASE_URL}#leaderboard`, label: i18n.t("nav.leaderboard") },
    //     { href: `${import.meta.env.BASE_URL}#market-share`, label: i18n.t("nav.marketShare") },
    //     { href: `${import.meta.env.BASE_URL}#token-cost`, label: i18n.t("nav.tokenCost") },
    //     { href: `${import.meta.env.BASE_URL}#session-cost`, label: i18n.t("nav.sessionCost") },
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
    //       <Show when={catalog()}>
    //         <Title>{compareTitle}</Title>
    //         <Meta name="description" content={compareDescription} />
    //         <LocaleLinks path={comparePath} />
    //         <Meta property="og:type" content="website" />
    //         <Meta property="og:site_name" content="Romacode" />
    //         <Meta property="og:title" content={compareTitle} />
    //         <Meta property="og:description" content={compareDescription} />
    //         <Meta property="og:url" content={compareUrl()} />
    //         <Meta property="og:image" content={statsUnfurlUrl} />
    //         <Meta property="og:image:type" content="image/png" />
    //         <Meta property="og:image:width" content="1200" />
    //         <Meta property="og:image:height" content="630" />
    //         <Meta property="og:image:alt" content={i18n.t("app.unfurlAlt")} />
    //         <Meta name="twitter:card" content="summary_large_image" />
    // // ... (truncated 61 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const comparePath = "/data/compare"
const compareTitle = "AI Model Comparison"
const compareDescription =
  "Compare AI models on key metrics including benchmarks, price, context length, and other model features."
const statsUnfurlPath = "banner.png"
const uptimeBars = Array.from({ length: 10 }, (_, index) => index)
const heroLabs = [
  { lab: "deepseek", label: "DeepSeek" },
  { lab: "openai", label: "OpenAI" },
  { lab: "anthropic", label: "Anthropic" },
] as const
const categoryTemplates = [
  {
    title: "Flagship models",
    description: "The latest top-tier model from major labs.",
    kind: "flagship",
  },
  {
    title: "Most affordable",
    description: "Compact, lower-cost picks for high-throughput use.",
    kind: "affordable",
  },
  {
    title: "Best for code",
    description: "Frequently chosen for programming tasks.",
    kind: "code",
  },
  {
    title: "Image generation",
    description: "Compare top image models on cost and quality.",
    kind: "image",
  },
] as const

type CompareSlot = "first" | "second"



function CompareHomeSelector(props: { models: ModelCatalogEntry[] }) {
  const [firstId, setFirstId] = createSignal("")
  const [secondId, setSecondId] = createSignal("")
  const [activeSlot, setActiveSlot] = createSignal<CompareSlot>()
  const modelById = createMemo(() => new Map(props.models.map((model) => [model.id, model])))
  const first = createMemo(() => modelById().get(firstId()))
  const second = createMemo(() => modelById().get(secondId()))
  const activeSelected = createMemo(() => (activeSlot() === "first" ? first() : second()))
  const activeBlockedId = createMemo(() => (activeSlot() === "first" ? secondId() : firstId()))
  const href = createMemo(() => {
    const firstModel = first()
    const secondModel = second()
    if (!firstModel || !secondModel || firstModel.id === secondModel.id) return undefined
    return comparisonHref(modelRefFromCatalog(firstModel), modelRefFromCatalog(secondModel))
  })

  createEffect(() => {
    if (!secondId() || secondId() !== firstId()) return
    setSecondId("")
  })

  createEffect(() => {
    const url = href()
    if (!url || typeof window === "undefined") return
    window.location.href = url
  })

  return (
    <form
      data-component="compare-home-selector"
      aria-label="Model comparison selector"
      onSubmit={(event) => event.preventDefault()}
    >
      <CompareHomeSelect
        selected={first()}
        label="First model"
        expanded={activeSlot() === "first"}
        onOpen={() => setActiveSlot("first")}
      />
      <CompareHomeSelect
        selected={second()}
        label="Second model"
        expanded={activeSlot() === "second"}
        onOpen={() => setActiveSlot("second")}
      />
      <Show when={activeSlot()}>
        {(slot) => (
          <CompareModelSelectModal
            models={props.models}
            selected={activeSelected()}
            blockedId={activeBlockedId()}
            label={slot() === "first" ? "Choose first model" : "Choose second model"}
            onClose={() => setActiveSlot(undefined)}
            onSelect={(model) => {
              if (slot() === "first") setFirstId(model.id)
              if (slot() === "second") setSecondId(model.id)
              setActiveSlot(undefined)
            }}
          />
        )}
      </Show>
    </form>
  )
}

function CompareHomeSelect(props: {
  selected: ModelCatalogEntry | undefined
  label: string
  expanded: boolean
  onOpen: () => void
}) {
  return (
    <button
      type="button"
      data-slot="compare-home-select-panel"
      data-selected={props.selected ? "true" : undefined}
      aria-label={props.label}
      aria-haspopup="dialog"
      aria-expanded={props.expanded}
      onClick={props.onOpen}
    >
      <span data-slot="compare-home-select-copy">
        <span data-slot="compare-home-plus" aria-hidden="true">
          +
        </span>
        <Show when={props.selected}>{(model) => <ModelAvatar model={model()} size="tiny" />}</Show>
        <span data-slot="compare-home-select-name">{props.selected?.name ?? "Select a model"}</span>
      </span>
    </button>
  )
}

function CompareModelSelectModal(props: {
  models: ModelCatalogEntry[]
  selected: ModelCatalogEntry | undefined
  blockedId: string
  label: string
  onClose: () => void
  onSelect: (model: ModelCatalogEntry) => void
}) {
  let searchInput: HTMLInputElement | undefined
  const [search, setSearch] = createSignal("")
  const [previewId, setPreviewId] = createSignal(props.selected?.id ?? "")
  const availableModels = createMemo(() => props.models.filter((model) => model.id !== props.blockedId))
  const filteredModels = createMemo(() => {
    const terms = search().trim().toLowerCase().split(/\s+/).filter(Boolean)
    if (terms.length === 0) return availableModels()
    return availableModels().filter((model) => terms.every((term) => modelSearchText(model).includes(term)))
  })
  const preview = createMemo(
    () => filteredModels().find((model) => model.id === previewId()) ?? filteredModels()[0] ?? availableModels()[0],
  )

  createEffect(() => {
    const selected = props.selected
    const fallback = selected && selected.id !== props.blockedId ? selected.id : filteredModels()[0]?.id
    if (!fallback) return
    if (availableModels().some((model) => model.id === previewId())) return
    setPreviewId(fallback)
  })

  createEffect(() => {
    const models = filteredModels()
    if (models.some((model) => model.id === previewId())) return
    setPreviewId(models[0]?.id ?? "")
  })

  createEffect(() => {
    if (typeof window === "undefined") return
    window.requestAnimationFrame(() => searchInput?.focus())
  })

  return (
    <div
      data-component="compare-model-modal-scrim"
      role="presentation"
      onClick={props.onClose}
      onKeyDown={(event) => {
        if (event.key !== "Escape") return
        props.onClose()
      }}
    >
      <div
        data-component="compare-model-modal"
       "#;

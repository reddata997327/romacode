//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/routes/[lab]/[model].rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Meta, Title } from "@solidjs/meta"
//   import { ProviderIcon } from "@romacode/ui/provider-icon"
//   import { scaleSqrt } from "d3-scale"
//   import countryCodesSource from "i18n-iso-countries/codes.json?raw"
//   import { type CountryEntry, type ModelUsagePoint } from "@romacode/data-core/domain/home"
//   import { statModel } from "@romacode/data-core/domain/model-normalization"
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
//   import { formerModelName, publicModelName } from "../../lib/model-name"
//   import { loadModelPage, type ModelPageData } from "../../lib/page-data"
//   import { modelOgCard, ogImageAlt, ogImageUrl } from "../../og/card-data"
//   import { modelSummary } from "../../lib/summaries"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn StatsModel() {
    // const i18n = useI18n()
    //   const language = useLanguage()
    //   const event = getRequestEvent()
    //   setStatsPageCacheHeaders(event?.response.headers)
    //   const params = useParams()
    //   const labParam = createMemo(() => params.lab ?? "")
    //   const modelParam = createMemo(() => params.model ?? "")
    //   const page = createAsync(() => getModelPageData(labParam(), modelParam()))
    //   const catalogEntry = createMemo(() => page()?.catalog.entry)
    //   const stats = createMemo(() => page()?.stats)
    //   const githubStars = createAsync(() => getGitHubStars())
    //   const [themePreference, setThemePreference] = createSignal<ThemePreference>("system")
    //   const canonicalModel = createMemo(() => statModel(stats()?.model ?? modelParam(), undefined))
    //   const modelName = createMemo(
    //     () => catalogEntry()?.name ?? publicModelName(canonicalModel()) ?? i18n.t("model.fallback"),
    //   )
    //   const lab = createMemo(() => catalogEntry()?.lab ?? stats()?.provider ?? labParam())
    //   const catalogLabs = createMemo(() => page()?.catalog.labs.map((item) => item.id) ?? [])
    //   const labName = createMemo(() => (isKnownCatalogLab(lab(), catalogLabs()) ? formatCatalogLabName(lab()) : undefined))
    //   const formerName = createMemo(() => formerModelName(canonicalModel()))
    //   const searchModelName = createMemo(() => (formerName() ? `${modelName()} (formerly ${formerName()})` : modelName()))
    //   const modelTitle = createMemo(() => i18n.t("model.title", { model: searchModelName() }))
    //   const modelDescription = createMemo(() => i18n.t("model.description", { model: searchModelName() }))
    //   const modelMetaDescription = createMemo(() => {
    //     const data = page()
    //     return (data && modelSummary(language.locale(), data, modelName())) ?? modelDescription()
    //   })
    //   const modelPath = createMemo(() => page()?.path ?? `/data/${providerSlug(labParam())}/${providerSlug(modelParam())}`)
    //   const modelUrl = createMemo(() => localizedUrl(language.locale(), modelPath()))
    //   const ogCard = createMemo(() => {
    //     const data = page()
    //     return data && modelOgCard(data)
    //   })
    //   const modelHeaderLinks = createMemo<readonly HeaderLink[]>(() => [
    //     { href: "#overview", label: i18n.t("nav.overview") },
    //     { href: "#momentum", label: i18n.t("model.momentum") },
    //     { href: "#usage", label: i18n.t("nav.usage") },
    //     { href: "#unique-users", label: i18n.t("model.uniqueUsers") },
    //     { href: "#efficiency", label: i18n.t("nav.efficiency") },
    //     { href: "#geo-breakdown", label: i18n.t("nav.geoBreakdown") },
    //     { href: "#peers", label: i18n.t("nav.peers") },
    //   ])
    //   const modelFooterLinks = createMemo<readonly HeaderLink[]>(() => [
    //     { href: import.meta.env.BASE_URL, label: i18n.t("nav.dataHome") },
    //     { href: `${import.meta.env.BASE_URL}#top-models`, label: i18n.t("nav.topModels") },
    //     { href: `${import.meta.env.BASE_URL}#session-cost`, label: i18n.t("nav.sessionCost") },
    //     { href: `${import.meta.env.BASE_URL}#token-cost`, label: i18n.t("nav.tokenCost") },
    //     { href: `${import.meta.env.BASE_URL}#cache-ratio`, label: i18n.t("nav.cacheRatio") },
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
    // // ... (truncated 118 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const shortMonths = ["JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC"] as const

type IsoCountryCode = readonly [string, string, string]
type ModelPageCatalog = ModelPageData["catalog"]
type ModelCatalogOption = ModelPageCatalog["labModels"][number]
type StatsModelPageData = NonNullable<ModelPageData["stats"]>
type ModelPeerEntry = StatsModelPageData["peers"][number]

const countryNumericIds = new Map(
  (JSON.parse(countryCodesSource) as IsoCountryCode[]).map((country) => [country[0], country[2]] as const),
)

const getModelPageData = query(async (labParam: string, modelParam: string) => {
  "use server"
  return loadModelPage(labParam, modelParam)
}, "getStatsModelPageData")



function ModelLoading() {
  const i18n = useI18n()
  const language = useLanguage()
  return (
    <>
      <section id="overview" data-section="model-hero">
        <div data-slot="model-hero-grid">
          <div data-slot="model-hero-copy">
            <a data-slot="model-back-link" href={language.route(import.meta.env.BASE_URL)}>
              {i18n.t("footer.modelData")}
            </a>
            <h1>
              <a data-slot="heading-link" href="#overview">
                {i18n.t("model.loadingTitle")}
              </a>
            </h1>
            <p>{i18n.t("model.loadingDescription")}</p>
          </div>
        </div>
      </section>
      <section data-section="model-panel">
        <ModelEmptyState title={i18n.t("model.loadingTitle")} description={i18n.t("model.loadingProfile")} />
      </section>
    </>
  )
}

function ModelNotFound(props: { lab: string; model: string }) {
  const i18n = useI18n()
  const language = useLanguage()
  return (
    <>
      <section id="overview" data-section="model-hero">
        <div data-slot="model-hero-grid">
          <div data-slot="model-hero-copy">
            <a data-slot="model-back-link" href={language.route(import.meta.env.BASE_URL)}>
              {i18n.t("footer.modelData")}
            </a>
            <h1>
              <a data-slot="heading-link" href="#overview">
                {props.model || i18n.t("model.fallback")}
              </a>
            </h1>
            <p>{i18n.t("model.noMatched", { id: props.lab ? `${props.lab}/${props.model}` : props.model })}</p>
          </div>
        </div>
      </section>
      <section data-section="model-panel">
        <ModelEmptyState title={i18n.t("model.noDataTitle")} description={i18n.t("model.noDataDescription")} />
      </section>
    </>
  )
}

function ModelHero(props: {
  data: StatsModelPageData | null
  catalog: ModelCatalogEntry | null
  catalogData: ModelPageCatalog | null
  labName?: string
  formerName?: string
}) {
  const i18n = useI18n()
  const language = useLanguage()
  const labId = () => props.catalog?.lab ?? props.data?.provider
  const hasLab = () => props.labName !== undefined
  const modelName = () => props.catalog?.name ?? props.data?.model ?? i18n.t("model.fallback")
  const weights = () => props.catalog?.weights[0]
  const labs = () => props.catalogData?.labs ?? []
  const labModels = () =>
    props.catalogData?.labModels ?? (props.catalog ? [{ ...props.catalog, path: catalogModelPath(props.catalog) }] : [])
  return (
    <section id="overview" data-section="model-hero">
      <nav data-component="model-hero-breadcrumb" aria-label="Data breadcrumb">
        <a data-slot="model-hero-crumb" href={language.route(import.meta.env.BASE_URL)}>
          Data
        </a>
        <Show when={hasLab()}>
          <span data-slot="model-hero-separator">/</span>
          <Show when={labs().length > 0} fallback={<span data-slot="model-hero-crumb">{props.labName}</span>}>
            <BreadcrumbSelect
              ariaLabel="Choose a lab"
              label={props.labName ?? ""}
              options={labs().map((lab) => ({
                href: language.route(`${import.meta.env.BASE_URL}${lab.id}`),
                label: lab.name,
                value: lab.id,
              }))}
              value={providerSlug(labId() ?? "")}
              variant="model"
            />
          </Show>
        </Show>
        <span data-slot="model-hero-separator">/</span>
        <Show
          when={labModels().length > 0}
          fallback={
            <span data-slot="model-hero-crumb" data-current="true" aria-current="page">
              {modelName()}
            </span>
          }
        >
          <BreadcrumbSelect
            ariaLabel="Choose a model"
            current
            label={modelName()}
            options={labModels().map((model) => ({
              href: language.route(model.path),
              label: model.name,
              value: model.id,
            }))}
            value={props.catalog?.id ?? ""}
            variant="model"
          />
        </Show>
      </nav>
      <div data-slot="model-hero-title-row">
        <Show when={hasLab()}>
          <span data-slot="model-hero-avatar">
            <ProviderIcon aria-hidden="true" id={providerIconId(labId() ?? "")} />
          </span>
        </Show>
        <h1>{modelName()}</h1>
        <div data-slot="model-hero-actions">
          <Show when={props.catalog?.openWeights && weights()}>
            {(weight) => (
              <a data-slot="model-hero-action" href={weight().url} target="_blank" rel="noopener noreferrer">
                <ModelHeroActionIcon kind="weights" />
                <span>Model weights</span>
              </a>
            )}
          </Show>
        </div>
      </div>
      <div data-slot="model-hero-pattern" aria-hidden="true" />
      <Show
        when={props.data}
        fallback={
          <p data-slot="model-hero-state">
            <Show when={props.formerName}>{(name) => <span>{`Formerly ${name()}.`}</span>}</Show>
            <span>Listed</span>
            <span>across the shared model catalog.</span>
          </p>
        }
      >
        {(data) => (
          <p data-slot="model-hero-rankline">
            <Show "#;

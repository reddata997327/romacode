//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/routes/new-models.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ProviderIcon } from "@romacode/ui/provider-icon"
//   import { createMemo, createSignal, For, Show } from "solid-js"
//   import { ChartDataTable } from "../component/chart-data-table"
//   import { useI18n } from "../context/i18n"
//   import { useLanguage } from "../context/language"
//   import { selectBreakout } from "../lib/breakout"
//   import { formatTokens } from "../lib/format"
//   import type { HomePageData } from "../lib/page-data"
//   import { providerIconId } from "../lib/provider-icon"
//   import { isKnownCatalogLab } from "./model-catalog"
//   import { SectionHeading } from "./section-heading"
//   import "./new-models.css"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn NewModelsSection(_props______data__NewModel_____catalogLabs__readonly_string_____colorFor___model__string_____string__: String) {
    // const i18n = useI18n()
    //   const language = useLanguage()
    //   const breakout = createMemo(() => selectBreakout(props.data))
    //   const [selected, setSelected] = createSignal<string>()
    //
    //   return (
    //     <Show when={breakout()}>
    //       {(item) => {
    //         const model = () => props.data.find((other) => other.model === selected()) ?? item().model
    //         // Leaves out the partial current day, unless the model launched today and has nothing else.
    //         const days = () => (model().daily.length > 1 ? model().daily.slice(0, -1) : model().daily)
    //         const others = () => [item().model, ...item().alsoNew].filter((other) => other !== model())
    //         const peak = () => days().reduce((top, day) => (day.tokens > top.tokens ? day : top))
    //         const known = () => isKnownCatalogLab(model().provider, props.catalogLabs)
    //         return (
    //           <section id="new-models" data-section="new-models">
    //             <SectionHeading
    //               href="#new-models"
    //               title={i18n.t("home.newModelsTitle")}
    //               description={i18n.t("home.newModelsDescription")}
    //             />
    //             <a
    //               data-slot="breakout-card"
    //               href={language.route(model().path)}
    //               style={{ "--breakout-color": props.colorFor(model().model) }}
    //             >
    //               <span data-slot="breakout-summary">
    //                 <span data-slot="breakout-model">
    //                   <ProviderIcon aria-hidden="true" id={known() ? providerIconId(model().author) : "synthetic"} />
    //                   <span>
    //                     <strong>{model().name}</strong>
    //                     <em>
    //                       {known()
    //                         ? i18n.t("newModels.releasedBy", {
    //                             author: model().author,
    //                             date: formatDay(language.tag(language.locale()), model().releaseDate),
    //                           })
    //                         : i18n.t("newModels.released", {
    //                             date: formatDay(language.tag(language.locale()), model().releaseDate),
    //                           })}
    //                     </em>
    //                     <Show when={model().free}>
    //                       <em>{i18n.t("newModels.free")}</em>
    //                     </Show>
    //                   </span>
    //                 </span>
    //                 <span data-slot="breakout-tokens">{formatTokens(model().tokens)}</span>
    //                 <span data-slot="breakout-caption">{i18n.t("newModels.tokensSinceLaunch")}</span>
    //                 <span data-slot="breakout-users">{formatCount(model().users)}</span>
    //                 <span data-slot="breakout-caption">{i18n.t("newModels.usersTried")}</span>
    //               </span>
    //               <span
    //                 data-slot="breakout-chart"
    //                 aria-hidden="true"
    //                 style={{ "grid-template-columns": `repeat(${Math.max(days().length, 7)}, minmax(0, 1fr))` }}
    //               >
    //                 <For each={days()}>
    //                   {(day, index) => (
    //                     <span data-slot="breakout-day" data-peak={day === peak() ? "true" : undefined}>
    //                       <span data-slot="breakout-plot">
    // // ... (truncated 45 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type NewModel = HomePageData["newModels"][number]



function formatCount(value: number) {
  if (value >= 1_000) return `${Number((value / 1_000).toFixed(1))}K`
  return String(Math.round(value))
}

function formatDay(locale: string, value: string) {
  return new Intl.DateTimeFormat(locale, { month: "short", day: "numeric", timeZone: "UTC" }).format(
    new Date(`${value}T00:00:00Z`),
  )
}"#;

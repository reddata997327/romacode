//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/share/embed.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defaultShareOptions, shareSizes, type ShareCard, type ShareOptions } from "./card"
//   import type { Period } from "../component/period-toggle"
//   import { translate, type Key } from "../i18n"
//   import type { SpeedMetric, WeightFilter } from "../lib/benchmarks"
//   import type { Locale } from "../lib/language"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const shareSections: Vec<&str> = vec!["top-models", "leaderboard", "unique-users", "retention", "session-cost", "token-cost", "cache-ratio", "market-share", "geo-breakdown", "comparison", "benchmarks", "model-speed"];
pub type ShareSection = String /* (typeof shareSections)[number] */; // original: type ShareSection = (typeof shareSections)[number]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShareView {
    pub period: Period,
    pub leaderboard: Period,
    pub benchmark: Option<String>,
    pub metric: Option<SpeedMetric>,
    pub weights: Option<WeightFilter>,
    pub model: Option<String>,
}
pub fn shareTitle(_locale: Locale, _section: ShareSection) {
    // return translate(locale, shareTitles[section])
}
pub fn embedUrl(_base: String, _card: String /* ShareCard & { view?: ShareView } */, _options: ShareOptions) {
    // const url = new URL(`embed/${card.id}`, base)
    //   url.searchParams.set("layout", options.layout)
    //   url.searchParams.set("size", options.size)
    //   url.searchParams.set("style", options.theme)
    //   if (card.id === "benchmarks" || card.id === "model-speed") {
    //     if (card.view?.benchmark) url.searchParams.set("benchmark", card.view.benchmark)
    //     if (card.view?.metric) url.searchParams.set("metric", card.view.metric)
    //     if (card.view?.weights) url.searchParams.set("weights", card.view.weights)
    //     if (card.view?.model) url.searchParams.set("model", card.view.model)
    //     return url
    //   }
    //   if (card.view) url.searchParams.set("period", card.view.period)
    //   if (card.view && (card.id === "top-models" || card.id === "leaderboard"))
    //     url.searchParams.set("leaderboard", card.view.leaderboard)
    //   return url
}
pub fn embedSnippet(_url: String, _title: String, _size: String /* ShareOptions["size"] */) {
    // const [width, height] = shareSizes[size]
    //   const style = `width:100%;max-width:${widths[size]}px;aspect-ratio:${width}/${height};border:0`
    //   return `<iframe src="${url}" title="Romacode Data: ${title}" style="${style}" loading="lazy"></iframe>`
}
pub fn embedSize(_size: String /* ShareOptions["size"] */, _maxWidth: f64) {
    // const [width, height] = shareSizes[size]
    //   const shown = Math.min(widths[size], maxWidth ?? Infinity)
    //   return { width: shown, height: Math.round((shown * height) / width) }
}
pub fn readEmbed(_section: String, _params: URLSearchParams) {
    // const pick = <T extends string>(values: readonly T[], value: string | null, fallback: T) =>
    //     values.find((item) => item === value) ?? fallback
    //   const options: ShareOptions = {
    //     ...defaultShareOptions,
    //     layout: pick(layouts, params.get("layout"), defaultShareOptions.layout),
    //     size: pick(Object.keys(shareSizes) as ShareOptions["size"][], pa
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Embeds: a section's share card on someone else's page, in an iframe of /data/embed/<section> (routes/embed). The
// URL carries the card's options, and the embed rebuilds the card from the latest data each time it loads.





// What a section's card depends on besides its data: the range its chart shows and, for Top Models, the leaderboard's.
// Benchmarks and Model Speed have no range: their card depends on the benchmark or metric chosen and the weights shown.
const shareTitles: Record<ShareSection, Key> = {
  "top-models": "nav.topModels",
  leaderboard: "nav.leaderboard",
  "unique-users": "nav.uniqueUsers",
  retention: "share.title.retention",
  "session-cost": "nav.sessionCost",
  "token-cost": "nav.tokenCost",
  "cache-ratio": "nav.cacheRatio",
  "market-share": "nav.marketShare",
  "geo-breakdown": "home.geoTitle",
  comparison: "share.title.comparison",
  benchmarks: "nav.benchmarks",
  "model-speed": "nav.modelSpeed",
}



const layouts = ["headline", "number", "chart"] as const
const themes = ["dark", "light", "leader"] as const
const periods = ["weekly", "daily"] as const
const metrics = ["tps", "ttft"] as const
const weights = ["all", "open", "proprietary"] as const

// The widest each size sits on a host page by default; the iframe shrinks with narrower columns.
const widths: Record<ShareOptions["size"], number> = { "4:5": 540, "1:1": 540, "9:16": 405, "16:9": 960 }



/** The iframe to paste: as wide as `widths` allows, as tall as its size's aspect ratio, and lazy-loaded. */




/** The section, view and options an embed URL asks for, falling back to the defaults for anything it doesn't name. */
ams.get("size"), defaultShareOptions.size),
    theme: pick(themes, params.get("style"), defaultShareOptions.theme),
  }
  const view: ShareView = {
    period: pick(periods, params.get("period"), "weekly"),
    leaderboard: pick(periods, params.get("leaderboard"), "weekly"),
    // Left out when the URL doesn't name them, for the cards (share/sections.ts) to choose.
    benchmark: params.get("benchmark") ?? undefined,
    metric: metrics.find((item) => item === params.get("metric")),
    weights: weights.find((item) => item === params.get("weights")),
    model: params.get("model") ?? undefined,
  }
  return { section: shareSections.find((item) => item === section), options, view }
}"#;

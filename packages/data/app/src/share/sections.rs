//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/share/sections.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import countryCodesSource from "i18n-iso-countries/codes.json?raw"
//   import type {
//   import type { Period } from "../component/period-toggle"
//   import { translate } from "../i18n"
//   import {
//   import { tag, type Locale } from "../lib/language"
//   import type { HomePageData } from "../lib/page-data"
//   import { providerIconId } from "../lib/provider-icon"
//   import { formatCatalogLabName, isKnownCatalogLab } from "../routes/model-catalog"
//   import type { ShareChart, ShareSeries } from "./card"
//   import { shareTitle, type ShareSection, type ShareView } from "./embed"
//   import type { ShareDraft, ShareFocus } from "./share"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn homeShareCard(_locale: Locale, _section: ShareSection, _data: HomePageData, _view: ShareView) {
    // const names = modelNames(data)
    //   if (section === "top-models")
    //     return topModelsCard(locale, data.usage[view.period], data.leaderboard[view.leaderboard], view)
    //   if (section === "unique-users") return uniqueUsersCard(locale, data.users[view.period], view.period, names)
    //   if (section === "retention") return retentionCard(locale, data.retention)
    //   if (section === "session-cost") return sessionCostCard(locale, data.sessionCost.slice(0, 16), names)
    //   if (section === "token-cost") return tokenCostCard(locale, data.tokenCost.slice(0, 13), names)
    //   if (section === "cache-ratio") return cacheRatioCard(locale, data.cacheRatio.slice(0, 16), names)
    //   if (section === "market-share") return marketShareCard(locale, data.market[view.period], view.period)
    //   if (section === "leaderboard")
    //     return leaderboardCard(locale, data.leaderboard[view.leaderboard], view.leaderboard, data.catalogLabs)
    //   if (section === "comparison") return comparisonCard(locale, data, data.catalogLabs)
    //   if (section === "benchmarks") return benchmarksCard(locale, data.benchmarks, view.benchmark, view.weights, view.model)
    //   if (section === "model-speed") return modelSpeedCard(locale, data.speed, view.metric, view.weights, view.model)
    //   return geoCard(locale, data.country.slice(0, 15))
}
// Original TypeScript signature (returns ShareDraft | undefined).
pub fn leaderboardCard(_locale: Locale, _entries: Vec<LeaderboardEntry>, _period: Period, _catalogLabs: Vec<String /* readonly string */>) {
    // const leader = entries[0]
    //   if (!leader) return undefined
    //   const when = translate(locale, period === "weekly" ? "share.when.past7Days" : "share.when.yesterday")
    //   const led = { name: leader.name, when, value: formatBillions(leader.tokens) }
    //   return {
    //     id: "leaderboard",
    //     locale,
    //     title: shareTitle(locale, "leaderboard"),
    //     range: translate(locale, period === "weekly" ? "share.range.past7Days" : "share.range.yesterday"),
    //     highlight: leader.name,
    //     headline: translate(locale, "share.led.headline", led),
    //     stat: { value: led.value, label: translate(locale, "share.led.stat", led) },
    //     chart: {
    //       kind: "podium",
    //       entries: entries.slice(0, 3).map((entry) => {
    //         const known = isKnownCatalogLab(entry.provider, catalogLabs)
    //         return {
    //           place: String(entry.rank).padStart(2, "0"),
    //           label: entry.model,
    //           provider: known ? formatCatalogLabName(entry.provider) : "",
    //           value: formatBillions(entry.tokens),
    //           change:
    //             entry.change === null
    //               ? translate(locale, "share.new")
    //               : entry.change > 0
    //                 ? `+${entry.change}%`
    //                 : `${entry.change}%`,
    //           tone: entry.change === null ? "new" : entry.change > 0 ? "up" : entry.change < 0 ? "down" : "flat",
    //           logo: known ? providerIconId(entry.author) : "synthetic",
    //         }
    //       }),
    //     },
    //     view: { period, leaderboard: period },
    //   }
}
// Original TypeScript signature (returns ShareDraft | undefined).
pub fn comparisonCard(_locale: Locale, _data: HomePageData, _catalogLabs: Vec<String /* readonly string */>) {
    // const [first, second] = data.leaderboard.weekly
    //   if (!first || !second) return undefined
    //   const pair = [first, second]
    //   const latest = data.users.daily.at(-2) ?? data.users.daily.at(-1)
    //   const measures: {
    //     label: string
    //     read: (model: string) => number | undefined
    //     format: (value: number) => string
    //     lower?: boolean
    //   }[] = [
    //     {
    //       label: translate(locale, "share.comparison.tokens"),
    //       read: (model) => pair.find((item) => item.model === model)?.tokens,
    //       format: formatBillions,
    //     },
    //     {
    //       label: translate(locale, "share.comparison.dailyUsers"),
    //       read: (model) => latest?.segments.find((item) => item.model === model)?.value,
    //       format: formatUsers,
    //     },
    //     {
    //       label: translate(locale, "share.comparison.retention"),
    //       read: (model) => data.retention.find((item) => item.model === model)?.rate,
    //       format: formatRetentionRate,
    //     },
    //     {
    //       label: translate(locale, "share.comparison.sessionCost"),
    //       read: (model) => data.sessionCost.find((item) => item.model === model)?.cost,
    //       format: formatSessionCost,
    //       lower: true,
    //     },
    //     {
    //       label: translate(locale, "share.comparison.outputPrice"),
    //       read: (model) => data.tokenCost.find((item) => item.model === model)?.total,
    //       format: formatDollars,
    //       lower: true,
    //     },
    //     {
    //       label: translate(locale, "share.comparison.cache"),
    //       read: (model) => data.cacheRatio.find((item) => item.model === model)?.ratio,
    //       format: formatRatio,
    //     },
    //   ]
    //   const rows = measures.flatMap((measure) => {
    //     const values = pair.map((item) => measure.read(item.model))
    //     if (values.some((value) => value === undefined)) return []
    //     const [a, b] = values as [number, number]
    //     const max = Math.max(a, b) || 1
    //     const min = Math.min(a, b)
    //     const lead = a === b ? -1 : a < b === Boolean(measure.lower) ? 0 : 1
    //     const scores = measure.lower ? [a ? min / a : 1, b ? min / b : 1] : [a / max, b / max]
    //     return [
    //       { label: measure.label, values: [measure.format(a), measure.format(b)], fills: [a / max, b / max], scores, lead },
    //     ]
    //   })
    //   const ratio = first.tokens / Math.max(1, second.tokens)
    //   const served = { first: first.name, second: second.name, ratio: `${ratio.toFixed(ratio >= 10 ? 0 : 1)}x` }
    //   return {
    //     id: "comparison",
    //     locale,
    // // ... (truncated 18 lines)
}
// Original TypeScript signature (returns ShareDraft | undefined).
pub fn topModelsCard(_locale: Locale, _usage: Vec<UsagePoint>, _leaderboard: String /* HomePageData["leaderboard"]["weekly"] */, _view: ShareView, _focus: String /* ShareFocus = {} */) {
    // const leader = leaderboard[0]
    //   const day = focus.day
    //   const chart = usageShareChart(
    //     locale,
    //     usage,
    //     (value) => formatTokens(value),
    //     translate(locale, "share.total.allModels"),
    //     day,
    //   )
    //   if (!chart || !leader) return undefined
    //   const variant = (next: ShareFocus) => topModelsCard(locale, usage, leaderboard, view, next)
    //   if (focus.lead === "total") {
    //     const sum =
    //       day === undefined
    //         ? formatTotalTokens(chart.columns.reduce((all, column) => all + column.values.reduce((a, b) => a + b, 0), 0))
    //         : chart.total.value
    //     const when =
    //       day === undefined
    //         ? translate(locale, view.period === "weekly" ? "share.when.pastWeeks" : "share.when.pastDays", {
    //             count: chart.columns.length,
    //           })
    //         : shareWhen(locale, chart, view.period)
    //     // Over the whole range the legend and the line under the chart add up the range too, to match the number.
    //     const ranged = (series: number) => chart.columns.reduce((all, column) => all + (column.values[series] ?? 0), 0)
    //     return {
    //       id: "top-models",
    //       locale,
    //       title: shareTitle(locale, "top-models"),
    //       range: day === undefined ? shareRange(locale, chart, view.period) : shareDate(locale, chart, view.period),
    //       headline: translate(locale, "share.total.headline", { value: sum, when }),
    //       stat: { value: sum, label: translate(locale, "share.total.stat", { when }) },
    //       chart:
    //         day === undefined
    //           ? {
    //               ...chart,
    //               series: chart.series.map((item, index) => ({ ...item, value: formatTotalTokens(ranged(index)) })),
    //               total: {
    //                 label: translate(locale, view.period === "weekly" ? "share.total.pastWeeks" : "share.total.pastDays", {
    //                   label: translate(locale, "share.total.allModels"),
    //                   count: chart.columns.length,
    //                 }),
    //                 value: sum,
    //               },
    //             }
    //           : chart,
    //       view,
    //       variant,
    //     }
    //   }
    //   if (day !== undefined) {
    //     const top = leadingSeries(chart)
    //     if (!top) return undefined
    //     const name = leaderboard.find((entry) => entry.model === top.key)?.name ?? top.label
    //     const led = { name, when: shareWhen(locale, chart, view.period), value: top.value }
    //     return {
    //       id: "top-models",
    //       locale,
    //       title: shareTitle(locale, "top-models"),
    //       range: shareDate(locale, chart, view.period),
    //       highlight: name,
    // // ... (truncated 24 lines)
}
// Original TypeScript signature (returns ShareDraft | undefined).
pub fn uniqueUsersCard(_locale: Locale, _users: Vec<UsagePoint>, _period: Period, _names: String /* Map<string */, _string_: String, _focus: String /* ShareFocus = {} */) {
    // const day = focus.day
    //   const chart = usageShareChart(locale, users, formatUsers, translate(locale, "share.total.allModels"), day)
    //   const top = chart && leadingSeries(chart)
    //   if (!chart || !top) return undefined
    //   const name = names.get(top.key) ?? top.label
    //   const had = { name, when: shareWhen(locale, chart, period), value: top.value }
    //   return {
    //     id: "unique-users",
    //     locale,
    //     title: shareTitle(locale, "unique-users"),
    //     range: day === undefined ? shareRange(locale, chart, period) : shareDate(locale, chart, period),
    //     highlight: name,
    //     headline: translate(locale, "share.users.headline", had),
    //     stat: { value: top.value, label: translate(locale, "share.users.stat", had) },
    //     chart,
    //     view: { period, leaderboard: "weekly" },
    //     // No Total: a person who used several models is in each of their rows, so the rows don't add up to people.
    //     variant: (next) => uniqueUsersCard(locale, users, period, names, { day: next.day }),
    //   }
    // }
    //
    // export function retentionCard(locale: Locale, retention: HomePageData["retention"]): ShareDraft | undefined {
    //   const top = retention[0]
    //   if (!top) return undefined
    //   const kept = { name: top.name, rate: formatRetentionRate(top.rate) }
    //   return {
    //     id: "retention",
    //     locale,
    //     title: shareTitle(locale, "retention"),
    //     range: translate(locale, "share.range.weekOverWeek"),
    //     highlight: top.name,
    //     headline: translate(locale, "share.retention.headline", kept),
    //     stat: { value: kept.rate, label: translate(locale, "share.retention.stat", kept) },
    //     chart: rankedShareChart(
    //       retention.map((item) => ({ label: item.model, value: formatRetentionRate(item.rate), fill: item.rate / 100 })),
    //     ),
    //   }
    // }
    //
    // export function sessionCostCard(
    //   locale: Locale,
    //   items: SessionCostEntry[],
    //   names: Map<string, string>,
    // ): ShareDraft | undefined {
    //   const top = items[0]
    //   const max = Math.max(0, ...items.map((item) => item.cost)) || 1
    //   if (!top) return undefined
    //   const name = names.get(top.model) ?? top.model
    //   const costs = { name, cost: formatSessionCost(top.cost) }
    //   return {
    //     id: "session-cost",
    //     locale,
    //     title: shareTitle(locale, "session-cost"),
    //     range: translate(locale, "share.range.perSession"),
    //     highlight: name,
    //     headline: translate(locale, "share.sessionCost.headline", costs),
    //     stat: { value: costs.cost, label: translate(locale, "share.sessionCost.stat", costs) },
    //     chart: rankedShareChart(
    //       items.map((item) => ({ label: item.model, value: formatSessionCost(item.cost), fill: item.cost / max })),
    //     ),
    // // ... (truncated 464 lines)
}
// Original TypeScript signature (returns ShareDraft | undefined).
pub fn retentionCard(_locale: Locale, _retention: String /* HomePageData["retention"] */) {
    // const top = retention[0]
    //   if (!top) return undefined
    //   const kept = { name: top.name, rate: formatRetentionRate(top.rate) }
    //   return {
    //     id: "retention",
    //     locale,
    //     title: shareTitle(locale, "retention"),
    //     range: translate(locale, "share.range.weekOverWeek"),
    //     highlight: top.name,
    //     headline: translate(locale, "share.retention.headline", kept),
    //     stat: { value: kept.rate, label: translate(locale, "share.retention.stat", kept) },
    //     chart: rankedShareChart(
    //       retention.map((item) => ({ label: item.model, value: formatRetentionRate(item.rate), fill: item.rate / 100 })),
    //     ),
    //   }
}
// Original TypeScript signature (returns ShareDraft | undefined).
pub fn sessionCostCard(_locale: Locale, _items: Vec<SessionCostEntry>, _names: String /* Map<string */, _string_: String) {
    // const top = items[0]
    //   const max = Math.max(0, ...items.map((item) => item.cost)) || 1
    //   if (!top) return undefined
    //   const name = names.get(top.model) ?? top.model
    //   const costs = { name, cost: formatSessionCost(top.cost) }
    //   return {
    //     id: "session-cost",
    //     locale,
    //     title: shareTitle(locale, "session-cost"),
    //     range: translate(locale, "share.range.perSession"),
    //     highlight: name,
    //     headline: translate(locale, "share.sessionCost.headline", costs),
    //     stat: { value: costs.cost, label: translate(locale, "share.sessionCost.stat", costs) },
    //     chart: rankedShareChart(
    //       items.map((item) => ({ label: item.model, value: formatSessionCost(item.cost), fill: item.cost / max })),
    //     ),
    //   }
}
// Original TypeScript signature (returns ShareDraft | undefined).
pub fn tokenCostCard(_locale: Locale, _items: Vec<TokenCostEntry>, _names: String /* Map<string */, _string_: String) {
    // const top = items.find((item) => item.total > 0) ?? items[0]
    //   const max = Math.max(0, ...items.map((item) => item.total)) || 1
    //   if (!top) return undefined
    //   const name = names.get(top.model) ?? top.model
    //   const price = { name, price: formatDollars(top.total) }
    //   return {
    //     id: "token-cost",
    //     locale,
    //     title: shareTitle(locale, "token-cost"),
    //     range: translate(locale, "share.range.outputPrice"),
    //     highlight: name,
    //     headline: translate(locale, "share.tokenCost.headline", price),
    //     stat: { value: price.price, label: translate(locale, "share.tokenCost.stat", price) },
    //     chart: rankedShareChart(
    //       items.map((item) => ({ label: item.model, value: formatDollars(item.total), fill: item.total / max })),
    //     ),
    //   }
}
// Original TypeScript signature (returns ShareDraft | undefined).
pub fn cacheRatioCard(_locale: Locale, _items: Vec<CacheRatioEntry>, _names: String /* Map<string */, _string_: String) {
    // const top = items[0]
    //   if (!top) return undefined
    //   const name = names.get(top.model) ?? top.model
    //   const served = { name, ratio: formatRatio(top.ratio) }
    //   return {
    //     id: "cache-ratio",
    //     locale,
    //     title: shareTitle(locale, "cache-ratio"),
    //     range: translate(locale, "share.range.inputShare"),
    //     highlight: name,
    //     headline: translate(locale, "share.cache.headline", served),
    //     stat: { value: served.ratio, label: translate(locale, "share.cache.stat", served) },
    //     chart: rankedShareChart(
    //       items.map((item) => ({ label: item.model, value: formatRatio(item.ratio), fill: item.ratio / 100 })),
    //     ),
    //   }
}
// Original TypeScript signature (returns ShareDraft | undefined).
pub fn marketShareCard(_locale: Locale, _days: Vec<MarketDay>, _period: Period, _focus: String /* ShareFocus = {} */) {
    // const day = focus.day
    //   const chart = marketShareChart(locale, days, getMarketAuthorOrder(days), day)
    //   const top = chart && leadingSeries(chart)
    //   if (!chart || !top) return undefined
    //   const served = { lab: top.label, share: top.value, when: shareWhen(locale, chart, period) }
    //   return {
    //     id: "market-share",
    //     locale,
    //     title: shareTitle(locale, "market-share"),
    //     range: day === undefined ? shareRange(locale, chart, period) : shareDate(locale, chart, period),
    //     highlight: top.label,
    //     headline: translate(locale, "share.market.headline", served),
    //     stat: { value: top.value, label: translate(locale, "share.market.stat", served) },
    //     chart,
    //     view: { period, leaderboard: "weekly" },
    //     variant: (next) => marketShareCard(locale, days, period, { day: next.day }),
    //   }
}
// Original TypeScript signature (returns ShareDraft | undefined).
pub fn benchmarksCard(_locale: Locale, _series: Vec<BenchmarkSeries>, _benchmark: String, _weights: String /* WeightFilter = "all" */, _model: String) {
    // const chosen = series.find((item) => item.id === benchmark) ?? series[0]
    //   const ranked = filterWeights(chosen?.entries ?? [], weights)
    //   if (!chosen || ranked.length === 0) return undefined
    //   const index = ranked.findIndex((item) => item.id === model)
    //   const lead = ranked[Math.max(0, index)]!
    //   const led = { name: lead.name, benchmark: chosen.label, score: formatScore(lead.score), rank: index + 1 }
    //   return {
    //     id: "benchmarks",
    //     locale,
    //     title: shareTitle(locale, "benchmarks"),
    //     untitled: true,
    //     range: weightedRange(locale, chosen.label, weights),
    //     highlight: lead.name,
    //     headline: translate(
    //       locale,
    //       weightedKey(weights, index > 0 ? "share.benchmarks.place" : "share.benchmarks.headline"),
    //       led,
    //     ),
    //     stat: { value: led.score, label: translate(locale, "share.benchmarks.stat", led) },
    //     chart: placedShareChart(ranked, index, (item) => ({
    //       label: item.name,
    //       value: formatScore(item.score),
    //       fill: item.score / 100,
    //     })),
    //     view: { period: "weekly", leaderboard: "weekly", benchmark: chosen.id, weights, model: ranked[index]?.id },
    //     models: ranked.map((item, place) => ({
    //       value: item.id,
    //       label: item.name,
    //       detail: `#${place + 1} · ${formatScore(item.score)}`,
    //     })),
    //     variant: (next) => benchmarksCard(locale, series, chosen.id, weights, next.model),
    //   }
}
// Original TypeScript signature (returns ShareDraft | undefined).
pub fn modelSpeedCard(_locale: Locale, _entries: String /* HomePageData["speed"] */, _metric: String /* SpeedMetric = "tps" */, _weights: String /* WeightFilter = "all" */, _model: String) {
    // const ranked = speedRanking(entries, metric, weights)
    //   if (ranked.length === 0) return undefined
    //   const index = ranked.findIndex((item) => item.model === model)
    //   const lead = ranked[Math.max(0, index)]!
    //   const value = (item: (typeof ranked)[number]) => (metric === "tps" ? formatSpeed(item.tps) : formatTtfb(item.ttfbMs))
    //   const measure = (item: (typeof ranked)[number]) => (metric === "tps" ? item.tps : item.ttfbMs)
    //   const max = Math.max(1, ...ranked.slice(0, rankLimit).map(measure), measure(lead))
    //   const fast = { name: lead.name, value: value(lead), rank: index + 1 }
    //   const key = metric === "tps" ? "share.speed.tps" : "share.speed.ttft"
    //   return {
    //     id: "model-speed",
    //     locale,
    //     title: shareTitle(locale, "model-speed"),
    //     untitled: true,
    //     range: weightedRange(locale, translate(locale, `${key}.range` as const), weights),
    //     highlight: lead.name,
    //     headline: translate(locale, weightedKey(weights, `${key}.${index > 0 ? "place" : "headline"}` as const), fast),
    //     stat: { value: fast.value, label: translate(locale, `${key}.stat` as const, fast) },
    //     chart: placedShareChart(ranked, index, (item) => ({
    //       label: item.name,
    //       value: value(item),
    //       fill: measure(item) / max,
    //     })),
    //     view: { period: "weekly", leaderboard: "weekly", metric, weights, model: ranked[index]?.model },
    //     models: ranked.map((item, place) => ({
    //       value: item.model,
    //       label: item.name,
    //       detail: `#${place + 1} · ${value(item)}`,
    //     })),
    //     variant: (next) => modelSpeedCard(locale, entries, metric, weights, next.model),
    //   }
}
// Original TypeScript signature (returns ShareDraft | undefined).
pub fn geoCard(_locale: Locale, _countries: Vec<CountryEntry>) {
    // const top = countries[0]
    //   if (!top) return undefined
    //   const max = Math.max(0, ...countries.map((country) => country.tokens)) || 1
    //   const name = (country: string) => formatCountryName(country, tag(locale), translate(locale, "home.unknown"))
    //   const sent = { country: name(top.country), share: formatGeoShare(top.share) }
    //   return {
    //     id: "geo-breakdown",
    //     locale,
    //     title: shareTitle(locale, "geo-breakdown"),
    //     range: translate(locale, "share.range.past2Months"),
    //     highlight: sent.country,
    //     headline: translate(locale, "share.geo.headline", sent),
    //     stat: { value: sent.share, label: translate(locale, "share.geo.stat", sent) },
    //     chart: rankedShareChart(
    //       countries.map((item) => ({
    //         label: name(item.country),
    //         value: `${formatGeoTokens(item.tokens)}  ${formatGeoShare(item.share)}`,
    //         fill: item.tokens / max,
    //       })),
    //     ),
    //   }
}
pub const usageColors: Vec<&str> = vec!["#ed6aff", "#a684ff", "#7c86ff", "#51a2ff", "#00d3f2", "#00d5be", "#00bc7d", "#9ae600", "#ffb900", "#ff6467", "#fb64b6"];
pub const otherUsageColor: &str = "#ff8904";
pub const marketColors: Vec<&str> = vec!["#ed6aff", "#a684ff", "#7c86ff", "#51a2ff", "#00d3f2", "#00d5be", "#00bc7d", "#9ae600", "#ffb900"];
pub type IsoCountryCode = String /* readonly [string, string, string] */; // original: type IsoCountryCode = readonly [string, string, string]
pub const countryNumericIds_SOURCE: &str = r#"new Map(
  (JSON.parse(countryCodesSource) as IsoCountryCode[]).map((country) => [country[0], country[2]] as const),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn usageTotal(_point: UsagePoint) {
    // return point.segments.reduce((sum, item) => sum + item.value, 0)
}
pub fn formatTokens(_value: f64) {
    // if (value >= 1) return `${value.toFixed(value >= 10 ? 0 : 1)}T`
    //   return `${Math.round(value * 1000)}B`
}
pub fn formatUsers(_value: f64) {
    // if (value >= 1_000_000) return `${(value / 1_000_000).toFixed(value >= 10_000_000 ? 0 : 1)}M`
    //   if (value >= 1_000) return `${(value / 1_000).toFixed(value >= 10_000 ? 0 : 1)}K`
    //   return new Intl.NumberFormat("en").format(Math.round(value))
}
pub fn formatRetentionRate(_value: f64) {
    // return `${value.toFixed(1)}%`
}
pub fn formatTotalTokens(_value: f64) {
    // return value >= 1000 ? `${new Intl.NumberFormat("en").format(Math.round(value))}T` : formatTokens(value)
}
pub fn formatBillions(_value: f64) {
    // if (value >= 1000) return `${(value / 1000).toFixed(value >= 10000 ? 0 : 1)}T`
    //   return `${value}B`
}
pub fn getTopModelsSegmentOrder(_data: Vec<UsagePoint>) {
    // return new Map(
    //     data.find((point) => point.segments.length > 0)?.segments.map((segment, index) => [segment.model, index]) ?? [],
    //   )
}
pub fn formatTopModelsMobileDate(_label: String) {
    // return label.split(" - ")[0] ?? label
}
pub fn countryNumericId(_country: String) {
    // return countryNumericIds.get(country.toUpperCase())?.padStart(3, "0")
}
pub fn formatCountryName(_country: String, _locale: String, _unknown: String) {
    // const code = country.toUpperCase()
    //   if (code === "ZZ") return unknown
    //   if (!countryNumericId(code)) return code
    //   return new Intl.DisplayNames([locale], { type: "region" }).of(code) ?? code
}
pub fn formatGeoTokens(_value: f64) {
    // return formatTrillions(value)
}
pub fn formatGeoShare(_value: f64) {
    // return `${value.toFixed(value > 0 && value < 1 ? 1 : 0)}%`
}
pub fn getMarketAuthorOrder(_data: Vec<MarketDay>) {
    // return getRankOrder(
    //     data.flatMap((day) => day.authors.map((author, index) => ({ key: author.author, value: author.tokens, index }))),
    //   )
}
pub fn getRankOrder(_items: Vec<String /* { key: string; value: number; index: number } */>) {
    // return new Map<string, number>(
    //     Object.values(
    //       items.reduce<Record<string, { key: string; value: number; index: number }>>((result, item) => {
    //         result[item.key] = {
    //           key: item.key,
    //           value: (result[item.key]?.value ?? 0) + item.value,
    //           index: Math.min(result[item.key]?.index ?? item.index, item.index),
    //         }
    //         return result
    //       }, {}),
    //     )
    //       .toSorted((a, b) => b.value - a.value || a.index - b.index || a.key.localeCompare(b.key))
    //       .map((item, index) => [item.key, index] as const),
    //   )
}
pub fn formatTrillions(_value: f64) {
    // if (value === 0) return "0"
    //   if (value < 0.001) return `${Number((value * 1_000_000).toFixed(value >= 0.00001 ? 0 : 1))}M`
    //   if (value < 1) return `${Number((value * 1_000).toFixed(value >= 0.01 ? 0 : 1))}B`
    //   return `${value.toFixed(value >= 10 ? 0 : 1)}T`
}
pub fn marketDateParts(_label: String) {
    // const [start, end] = label.split(" - ")
    //   return { start: start ?? label, end: end ?? start ?? label }
}
pub fn getRankColor(_key: String, _fallbackIndex: f64, _order: String /* Map<string */, _number_: String, _colors: Vec<String /* readonly string */>) {
    // return colors[order.get(key) ?? fallbackIndex] ?? "var(--stats-text)"
}
pub fn formatRatio(_value: f64) {
    // return `${value.toFixed(value > 0 && value < 10 ? 1 : 0)}%`
}
pub fn formatDollars(_value: f64) {
    // return `$${value.toFixed(value > 0 && value < 0.01 ? 4 : 2)}`
}
pub fn formatScore(_value: f64) {
    // return `${value.toFixed(1)}%`
}
pub fn formatSpeed(_value: f64) {
    // return `${Math.round(value)} tok/s`
}
pub fn formatSessionCost(_value: f64) {
    // return `$${value.toFixed(4)}`
}
pub const shareSeriesLimit: i64 = 6;
pub const shareOtherColor: &str = "#6b6b6b";
pub fn usageShareChart(_locale: Locale, _data: Vec<UsagePoint>, _format: String /* (value: number) => string */, _total: String, _day: f64) {
    // const points = data.length > 1 ? data.slice(0, -1) : data
    //   const order = getTopModelsSegmentOrder(points)
    //   const keys = [...order.keys()].filter((key) => key !== "Other").slice(0, shareSeriesLimit)
    //   return stackedShareChart(
    //     locale,
    //     points.map((point) => ({
    //       label: shareDay(locale, point.start),
    //       start: point.start,
    //       values: new Map(point.segments.map((segment) => [segment.model, segment.value])),
    //     })),
    //     keys.map((key) => ({ key, label: key, color: getRankColor(key, 0, order, usageColors) })),
    //     format,
    //     false,
    //     total,
    //     day,
    //   )
}
pub fn marketShareChart(_locale: Locale, _data: Vec<MarketDay>, _order: String /* Map<string */, _number_: String, _day: f64) {
    // const days = data.length > 1 ? data.slice(0, -1) : data
    //   const keys = [...order.keys()].filter((key) => key !== "Other").slice(0, shareSeriesLimit)
    //   return stackedShareChart(
    //     locale,
    //     days.map((day) => ({
    //       label: shareDay(locale, day.start),
    //       start: day.start,
    //       values: new Map(day.authors.map((author) => [author.author, author.share])),
    //     })),
    //     keys.map((key) => ({
    //       key,
    //       label: formatCatalogLabName(key),
    //       color: getRankColor(key, 0, order, marketColors),
    //     })),
    //     (value) => `${value.toFixed(1)}%`,
    //     true,
    //     translate(locale, "share.total.allLabs"),
    //     day,
    //   )
}
// Original TypeScript signature (returns Extract<ShareChart,).
pub fn stackedShareChart(_locale: Locale, _columns: Vec<String /* { label: string; start?: string; values: Map<string, number> } */>, _named: String /* Omit<ShareSeries */, __value____: String, _format: String /* (value: number) => string */, _normalized: bool, _total: String, _day: f64) {
    // kind: "stacked"
}
// Original TypeScript signature (returns ShareChart).
pub fn rankedShareChart(_rows: Vec<String /* { label: string; value: string; fill: number } */>) {
    // return {
    //     kind: "ranked",
    //     rows: rows.map((row, index) => ({ ...row, rank: String(index + 1).padStart(2, "0") })),
    //   }
}
pub fn modelNames(_data: HomePageData) {
    // return new Map(
    //     [...data.leaderboard.weekly, ...data.leaderboard.daily, ...data.retention].map((entry) => [
    //       entry.model,
    //       entry.name,
    //     ]),
    //   )
}
pub fn leadingSeries(_chart: String /* Extract<ShareChart */, ___kind___stacked____: String) {
    // const last = chart.columns.at(chart.day ?? -1)?.values ?? []
    //   return chart.series
    //     .map((item, index) => ({ item, value: last[index] ?? 0 }))
    //     .filter((entry) => entry.item.key !== "other")
    //     .toSorted((a, b) => b.value - a.value)[0]?.item
}
pub fn shareRange(_locale: Locale, _chart: String /* Extract<ShareChart */, ___kind___stacked____: String, _period: Period) {
    // return translate(locale, period === "weekly" ? "share.range.pastWeeks" : "share.range.pastDays", {
    //     count: chart.columns.length,
    //   })
}
pub fn shareWhen(_locale: Locale, _chart: String /* Extract<ShareChart */, ___kind___stacked____: String, _period: Period) {
    // const date = chart.columns.at(chart.day ?? -1)?.label ?? ""
    //   return translate(locale, period === "weekly" ? "share.when.week" : "share.when.day", { date })
}
pub fn shareDate(_locale: Locale, _chart: String /* Extract<ShareChart */, ___kind___stacked____: String, _period: Period) {
    // const date = chart.columns.at(chart.day ?? -1)?.label ?? ""
    //   return period === "weekly" ? translate(locale, "share.range.weekOf", { date }) : date
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The share cards for the home page's sections, built from their data alone, so the page's share buttons and the
// embeds (routes/embed) draw the same card. With the formatters and colours the page's charts use too.












/** A section's card from the whole page's data, as its share button would make it with `view`. */


type LeaderboardEntry = HomePageData["leaderboard"]["weekly"][number]

// The leaderboard's top three, as its featured cards show them.


// The top two models of the past week, head to head on every measure the page has for both.


// `focus.day` is one column of the chart to share instead of the whole range: its headline, number and legend, the
// day broken down. `focus.lead` leads the card with the top model or with all tokens. A card's `variant` makes it
// again for another focus, for the editor's Date and Lead with rows."#;

//! Rust counterpart of the TypeScript module `romacode/packages/data/core/src/domain/home.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Client } from "@planetscale/database"
//   import { Effect } from "effect"
//   import { Resource } from "../resource"
//   import type { ModelStatMetric } from "./model"
//   import { RETIRED_STAT_PROVIDERS, statProvider } from "./model-normalization"
//   import { isMissingRetentionTable } from "./retention"
//   import { DATA_SITE_TIERS, normalizeTier, startOfIsoWeek, type StatGrain } from "./stat"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum UsageProduct {
    AllUsers,
    Zen,
    Go,
    Enterprise,
}
impl UsageProduct {
    pub fn as_str(&self) -> &'static str {
        match self {
            UsageProduct::AllUsers => "All Users",
            UsageProduct::Zen => "Zen",
            UsageProduct::Go => "Go",
            UsageProduct::Enterprise => "Enterprise",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum TokenProduct {
    Zen,
    Go,
    Enterprise,
}
impl TokenProduct {
    pub fn as_str(&self) -> &'static str {
        match self {
            TokenProduct::Zen => "Zen",
            TokenProduct::Go => "Go",
            TokenProduct::Enterprise => "Enterprise",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum UsageRange {
    1D,
    1W,
    2W,
    1M,
    2M,
    3M,
    Ytd,
    All,
}
impl UsageRange {
    pub fn as_str(&self) -> &'static str {
        match self {
            UsageRange::1D => "1D",
            UsageRange::1W => "1W",
            UsageRange::2W => "2W",
            UsageRange::1M => "1M",
            UsageRange::2M => "2M",
            UsageRange::3M => "3M",
            UsageRange::Ytd => "YTD",
            UsageRange::All => "ALL",
        }
    }
}
pub type UsagePoint = String /* { date: string */; // original: type UsagePoint = { date: string
pub type MarketDay = String /* {
  date: string
  start: string
  end: string
  total: number
  authors: { author: string */; // original: type MarketDay = {
  date: string
  start: string
  end: string
  total: number
  authors: { author: string
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LeaderboardEntry {
    pub model: String,
    pub provider: String,
    pub tokens: f64,
    pub change: String /* number | null */,
    pub rank: f64,
}
pub type TokenCostEntry = String /* { model: string */; // original: type TokenCostEntry = { model: string
pub type CacheRatioEntry = String /* { model: string */; // original: type CacheRatioEntry = { model: string
pub type SessionCostEntry = String /* { model: string */; // original: type SessionCostEntry = { model: string
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpeedEntry {
    pub model: String,
    pub provider: String,
    pub tps: f64,
    pub ttfbMs: f64,
    pub requests: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RetentionEntry {
    pub model: String,
    pub provider: String,
    pub rate: f64,
    pub eligibleUserWeeks: f64,
    pub retainedUserWeeks: f64,
    pub rank: String /* number | null */,
}
pub type CountryEntry = String /* { country: string */; // original: type CountryEntry = { country: string
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NewModelDay {
    pub date: String,
    pub tokens: f64,
    pub users: f64,
    pub sessions: f64,
    pub share: f64,
    pub rank: f64,
}
pub type NewModelCandidate = String /* {
  model: string
  provider: string
  author: string
  firstSeen: string
  tokens: number
  sessions: number
  peakUsers: number
  daily: NewModelDay[]
  // Distinct users per ISO week, keyed by the week's Monday. Weeks are the widest grain with distinct counts.
  weekly: { week: string */; // original: type NewModelCandidate = {
  model: string
  provider: string
  author: string
  firstSeen: string
  tokens: number
  sessions: number
  peakUsers: number
  daily: NewModelDay[]
  // Distinct users per ISO week, keyed by the week's Monday. Weeks are the widest grain with distinct counts.
  weekly: { week: string
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelUsagePoint {
    pub date: String,
    pub start: String,
    pub end: String,
    pub tokens: f64,
    pub users: f64,
    pub sessions: f64,
    pub cost: f64,
}
pub type ModelMixEntry = String /* { label: string */; // original: type ModelMixEntry = { label: string
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelPeerEntry {
    pub model: String,
    pub provider: String,
    pub rank: f64,
    pub tokens: f64,
    pub share: f64,
    pub slug: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LabUsageModelEntry {
    pub model: String,
    pub provider: String,
    pub tokens: f64,
    pub share: f64,
    pub slug: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StatsModelData {
    pub updatedAt: String /* string | null */,
    pub model: String,
    pub slug: String,
    pub provider: String,
    pub rank: String /* number | null */,
    pub previousRank: String /* number | null */,
    pub totalModels: f64,
    pub tokenShare: f64,
    pub tokenChange: f64,
    pub weeklyRetention: String /* RetentionEntry | null */,
    pub totals: String /* { */,
    pub sessions: f64,
    pub uniqueUsers: f64,
    pub tokens: f64,
    pub cost: f64,
    pub tokensPerSession: f64,
    pub costPerSession: f64,
    pub costPerMillion: f64,
    pub cacheRatio: f64,
    pub usage: Vec<ModelUsagePoint>,
    pub weeklyUsage: Vec<ModelUsagePoint>,
    pub tokenMix: Vec<ModelMixEntry>,
    pub country: Vec<CountryEntry>,
    pub peers: Vec<ModelPeerEntry>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StatsLabData {
    pub updatedAt: String /* string | null */,
    pub provider: String,
    pub tokenShare: f64,
    pub tokenChange: f64,
    pub totals: String /* { */,
    pub sessions: f64,
    pub tokens: f64,
    pub models: f64,
    pub usage: Vec<ModelUsagePoint>,
    pub weeklyUsage: Vec<ModelUsagePoint>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StatsModelComparisonEntry {
    pub updatedAt: String /* string | null */,
    pub model: String,
    pub slug: String,
    pub provider: String,
    pub rank: String /* number | null */,
    pub previousRank: String /* number | null */,
    pub totalModels: f64,
    pub tokenShare: f64,
    pub tokenChange: f64,
    pub weeklyRetention: String /* RetentionEntry | null */,
    pub totals: String /* StatsModelData["totals"] */,
    pub usage: Vec<ModelUsagePoint>,
    pub weeklyUsage: Vec<ModelUsagePoint>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StatsModelComparisonInput {
    pub provider: String,
    pub model: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StatsModelComparisonData {
    pub updatedAt: String /* string | null */,
    pub models: Vec<String /* (StatsModelComparisonEntry | null) */>,
}
pub type StatsHomeData = Vec<String /* {
  updatedAt: string | null
  usage: Record<UsageProduct, Record<UsageRange, UsagePoint[]>>
  users: Record<UsageProduct, Record<UsageRange, UsagePoint[]>>
  leaderboard: Record<UsageProduct, Record<UsageRange, LeaderboardEntry[]>>
  market: Record<UsageRange, MarketDay[]>
  weekly: { usage: UsagePoint */>; // original: type StatsHomeData = {
  updatedAt: string | null
  usage: Record<UsageProduct, Record<UsageRange, UsagePoint[]>>
  users: Record<UsageProduct, Record<UsageRange, UsagePoint[]>>
  leaderboard: Record<UsageProduct, Record<UsageRange, LeaderboardEntry[]>>
  market: Record<UsageRange, MarketDay[]>
  weekly: { usage: UsagePoint[]
#[derive(Debug, Clone, Default)]
pub struct StatsDataError {
}

impl StatsDataError {
    pub fn new(_readonly_cause__unknown: String) -> Self {
        Default::default()
    }

}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RetentionMetricRow {
    pub cohortDate: String,
    pub updatedAt: f64,
    pub provider: String,
    pub model: String,
    pub eligibleUsers: f64,
    pub retainedUsers: f64,
}
// Original TypeScript signature (returns Effect.Effect<StatsHomeData, StatsDataError>).
pub fn getStatsHomeData() {
    // return Effect.tryPromise({
    //     try: async () => {
    //       const [modelRows, weekRows, retentionRows] = await Promise.all([
    //         listModelStats("day"),
    //         listModelStats("week"),
    //         listRetentionWeekly(),
    //       ])
    //       const window = modelRowsWindow(modelRows, "2M")
    //       const geoRows = window ? await listCountryTotals(window) : []
    //       return buildStatsHomeData(modelRows, weekRows, geoRows, retentionRows)
    //     },
    //     catch: (cause) => new StatsDataError(cause),
    //   })
}
// Original TypeScript signature (returns Effect.Effect<StatsModelData | null, StatsDataError>).
pub fn getStatsModelData(_model: String, _provider: String) {
    // return Effect.tryPromise({
    //     try: async () => {
    //       const [modelRows, weekRows, retentionRows] = await Promise.all([
    //         listModelStats("day"),
    //         listModelStats("week"),
    //         listRetentionWeekly(),
    //       ])
    //       const normalized = normalizeStatRows(modelRows)
    //       const resolvedModel = resolveModelName(model, normalized, provider)
    //       if (!resolvedModel) return null
    //       const window = modelRowsWindow(modelRows, "2M")
    //       const resolvedProvider = resolveModelProvider(resolvedModel, normalized, provider)
    //       const countryRows = window
    //         ? await listCountryTotals(window, { model: resolvedModel, provider: resolvedProvider })
    //         : []
    //       return buildStatsModelData(
    //         resolvedModel,
    //         modelRows,
    //         weekRows,
    //         countryRows.length === 0 && window && resolvedProvider && resolvedProvider !== "unknown"
    //           ? await listCountryTotals(window, { model: resolvedModel, provider: "unknown" })
    //           : countryRows,
    //         provider,
    //         retentionRows,
    //       )
    //     },
    //     catch: (cause) => new StatsDataError(cause),
    //   })
}
// Original TypeScript signature (returns Effect.Effect<StatsLabData | null, StatsDataError>).
pub fn getStatsLabData(_provider: String) {
    // return Effect.tryPromise({
    //     try: async () => {
    //       const [modelRows, weekRows, userRows] = await Promise.all([
    //         listModelStats("day"),
    //         listModelStats("week"),
    //         listProviderUsers(),
    //       ])
    //       return buildStatsLabData(provider, modelRows, weekRows, userRows)
    //     },
    //     catch: (cause) => new StatsDataError(cause),
    //   })
}
pub fn getStatsModelUpdates() {
    // return Effect.tryPromise({
    //     try: async () =>
    //       Object.values(
    //         normalizeStatRows(await listModelStats("day")).reduce<
    //           Record<string, { provider: string; model: string; updatedAt: number }>
    //         >((result, row) => {
    //           const key = modelKey(row.provider, row.model)
    //           result[key] = {
    //             provider: row.provider,
    //             model: row.model,
    //             updatedAt: Math.max(result[key]?.updatedAt ?? 0, row.updatedAt),
    //           }
    //           return result
    //         }, {}),
    //       ),
    //     catch: (cause) => new StatsDataError(cause),
    //   })
}
// Original TypeScript signature (returns Effect.Effect<StatsModelComparisonData, StatsDataError>).
pub fn getStatsModelsComparisonData(_models: Vec<String /* readonly StatsModelComparisonInput */>) {
    // return Effect.tryPromise({
    //     try: async () => {
    //       const [rows, weekRows, retentionRows] = await Promise.all([
    //         listModelStats("day"),
    //         listModelStats("week"),
    //         listRetentionWeekly(),
    //       ])
    //       const entries = models.map((model) =>
    //         toComparisonEntry(buildStatsModelData(model.model, rows, weekRows, [], model.provider, retentionRows)),
    //       )
    //       const latest = entries
    //         .map((model) => model?.updatedAt)
    //         .flatMap((value) => (value ? [dateTime(value)] : []))
    //         .toSorted((a, b) => b - a)[0]
    //       return {
    //         updatedAt: latest === undefined ? null : new Date(latest).toISOString(),
    //         models: entries,
    //       }
    //     },
    //     catch: (cause) => new StatsDataError(cause),
    //   })
}
pub const getStatsModelComparisonData_SOURCE: &str = r#"(
  firstProvider: string,
  firstModel: string,
  secondProvider: string,
  secondModel: string,
) =>
  getStatsModelsComparisonData([
    { provider: firstProvider, model: firstModel },
    { provider: secondProvider, model: secondModel },
  ])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns StatsHomeData).
pub fn buildStatsHomeData(_modelRows: Vec<ModelStatMetric>, _weekRows: Vec<ModelStatMetric>, _countryRows: Vec<CountryTotalRow>, _retentionRows: Vec<RetentionMetricRow>) {
    // const normalized = normalizeStatRows(modelRows)
    //   if (normalized.length === 0) return emptyStatsHomeData()
    //
    //   const earliest = Math.min(...normalized.map((row) => row.periodStart))
    //   const latest = Math.max(...normalized.map((row) => row.periodStart))
    //   const latestUpdate = Math.max(...normalized.map((row) => row.updatedAt), ...countryRows.map((row) => row.updatedAt))
    //   const rankWindow = getWindow("1W", earliest, latest)
    //   const weekly = normalizeStatRows(weekRows)
    //   const weeks = weekBuckets(latest)
    //
    //   return {
    //     updatedAt: new Date(latestUpdate).toISOString(),
    //     usage: createUsageProductRecord((product) =>
    //       createRangeRecord((range) =>
    //         buildUsagePoints(
    //           normalized,
    //           product,
    //           createBuckets(getWindow(range, earliest, latest), range),
    //           topModels(normalized, product, rankWindow, "tokens"),
    //           "tokens",
    //         ),
    //       ),
    //     ),
    //     users: createUsageProductRecord((product) =>
    //       createRangeRecord((range) =>
    //         buildUsagePoints(
    //           normalized,
    //           product,
    //           createBuckets(getWindow(range, earliest, latest), range),
    //           topModels(normalized, product, rankWindow, "users"),
    //           "users",
    //         ),
    //       ),
    //     ),
    //     leaderboard: createUsageProductRecord((product) =>
    //       createRangeRecord((range) =>
    //         // Today is still partial, so the one-day leaderboard ranks yesterday.
    //         buildLeaderboard(
    //           normalized,
    //           product,
    //           range === "1D"
    //             ? getWindow("1D", earliest, Math.max(earliest, latest - DAY_MS))
    //             : getWindow("1W", earliest, latest),
    //         ),
    //       ),
    //     ),
    //     market: createRangeRecord((range) =>
    //       buildMarketShare(normalized, SITE_PRODUCT, createBuckets(getWindow(range, earliest, latest), range)),
    //     ),
    //     weekly: {
    //       usage: buildUsagePoints(
    //         weekly,
    //         SITE_PRODUCT,
    //         weeks,
    //         weeklyModels(normalized, weekly, weeks, rankWindow, "tokens"),
    //         "tokens",
    //       ),
    //       users: buildUsagePoints(
    //         weekly,
    //         SITE_PRODUCT,
    // // ... (truncated 24 lines)
}
// Original TypeScript signature (returns StatsModelData | null).
pub fn buildStatsModelData(_modelParam: String, _modelRows: Vec<ModelStatMetric>, _weekRows: Vec<ModelStatMetric>, _countryRows: Vec<CountryTotalRow>, _providerParam: String, _retentionRows: Vec<String /* RetentionMetricRow[] = */>) {
    // const normalized = normalizeStatRows(modelRows)
    //   if (normalized.length === 0) return null
    //
    //   const model = resolveModelName(modelParam, normalized, providerParam)
    //   if (!model) return null
    //
    //   const modelScopedRows = normalized.filter((row) => row.model === model)
    //   const earliest = Math.min(...normalized.map((row) => row.periodStart))
    //   const latest = Math.max(...normalized.map((row) => row.periodStart))
    //   const latestUpdate = Math.max(...modelScopedRows.map((row) => row.updatedAt))
    //   const window = getWindow("2M", earliest, latest)
    //   const rankWindow = getWindow("1W", earliest, latest)
    //   const currentRows = rowsForProduct(modelScopedRows, SITE_PRODUCT, window.start, window.end)
    //   const previousRows = rowsForProduct(modelScopedRows, SITE_PRODUCT, window.previousStart, window.previousEnd)
    //   const current = combineRowsForModel(model, currentRows)
    //   const previous = combineRowsForModel(model, previousRows)
    //   const rankPeers = aggregateByModelName(rowsForProduct(normalized, SITE_PRODUCT, rankWindow.start, rankWindow.end))
    //     .filter((item) => item.totalTokens > 0)
    //     .toSorted((a, b) => b.totalTokens - a.totalTokens || a.model.localeCompare(b.model))
    //   const previousRankPeers = aggregateByModelName(
    //     rowsForProduct(normalized, SITE_PRODUCT, rankWindow.previousStart, rankWindow.previousEnd),
    //   )
    //     .filter((item) => item.totalTokens > 0)
    //     .toSorted((a, b) => b.totalTokens - a.totalTokens || a.model.localeCompare(b.model))
    //   const windowPeers = aggregateByModelName(rowsForProduct(normalized, SITE_PRODUCT, window.start, window.end))
    //     .filter((item) => item.totalTokens > 0)
    //     .toSorted((a, b) => b.totalTokens - a.totalTokens || a.model.localeCompare(b.model))
    //   const rankIndex = rankPeers.findIndex((item) => item.model === model)
    //   const rank = rankIndex >= 0 ? rankIndex + 1 : null
    //   const previousRankIndex = previousRankPeers.findIndex((item) => item.model === model)
    //   const peerRank = rankIndex >= 0 ? rankIndex + 1 : 1
    //   const totalTokens = windowPeers.reduce((sum, item) => sum + item.totalTokens, 0)
    //   const peerTokens = rankPeers.reduce((sum, item) => sum + item.totalTokens, 0)
    //   const weeklyRetention = buildRetentionEntries(retentionRows).find((item) => item.model === model) ?? null
    //
    //   return {
    //     updatedAt: Number.isFinite(latestUpdate) ? new Date(latestUpdate).toISOString() : null,
    //     model,
    //     slug: modelSlug(model),
    //     provider: current.provider,
    //     author: formatProvider(current.provider),
    //     rank,
    //     previousRank: previousRankIndex >= 0 ? previousRankIndex + 1 : null,
    //     totalModels: windowPeers.length,
    //     tokenShare: totalTokens > 0 ? round((current.totalTokens / totalTokens) * 100, 2) : 0,
    //     tokenChange: percentChange(current.totalTokens, previous.totalTokens),
    //     weeklyRetention,
    //     totals: {
    //       sessions: current.sessions,
    //       uniqueUsers: current.uniqueUsers,
    //       tokens: current.totalTokens,
    //       cost: round(microcentsToDollars(current.totalCostMicrocents), 2),
    //       tokensPerSession: current.sessions > 0 ? Math.round(current.totalTokens / current.sessions) : 0,
    //       costPerSession:
    //         current.sessions > 0 ? round(microcentsToDollars(current.totalCostMicrocents) / current.sessions, 4) : 0,
    //       costPerMillion: costPerMillion(current.totalCostMicrocents, current.totalTokens),
    //       cacheRatio:
    //         current.inputTokens + current.cacheReadTokens > 0
    //           ? round((current.cacheReadTokens / (current.inputTokens + current.cacheReadTokens)) * 100, 1)
    //           : 0,
    // // ... (truncated 10 lines)
}
// Original TypeScript signature (returns StatsLabData | null).
pub fn buildStatsLabData(_providerParam: String, _modelRows: Vec<ModelStatMetric>, _weekRows: Vec<ModelStatMetric>, _userRows: Vec<ProviderUserRow>) {
    // const normalized = normalizeStatRows(modelRows)
    //   if (normalized.length === 0) return null
    //
    //   const provider = resolveProviderName(providerParam, normalized)
    //   if (!provider) return null
    //
    //   const providerRows = normalized.filter((row) => providerMatches(row.provider, provider))
    //   if (providerRows.length === 0) return null
    //   const providerUsers = userRows.filter((row) => providerMatches(row.provider, provider))
    //
    //   const earliest = Math.min(...normalized.map((row) => row.periodStart))
    //   const latest = Math.max(...normalized.map((row) => row.periodStart))
    //   const latestUpdate = Math.max(...providerRows.map((row) => row.updatedAt))
    //   const window = getWindow("2M", earliest, latest)
    //   const currentRows = rowsForProduct(providerRows, SITE_PRODUCT, window.start, window.end)
    //   const previousRows = rowsForProduct(providerRows, SITE_PRODUCT, window.previousStart, window.previousEnd)
    //   const current = combineRowsForModel("", currentRows)
    //   const previous = combineRowsForModel("", previousRows)
    //   const allCurrent = aggregateByModel(rowsForProduct(normalized, SITE_PRODUCT, window.start, window.end))
    //   const totalTokens = allCurrent.reduce((sum, item) => sum + item.totalTokens, 0)
    //   const models = aggregateByModel(currentRows)
    //     .filter((item) => item.totalTokens > 0)
    //     .toSorted((a, b) => b.totalTokens - a.totalTokens || a.model.localeCompare(b.model))
    //
    //   return {
    //     updatedAt: Number.isFinite(latestUpdate) ? new Date(latestUpdate).toISOString() : null,
    //     provider,
    //     author: formatProvider(provider),
    //     tokenShare: totalTokens > 0 ? round((current.totalTokens / totalTokens) * 100, 2) : 0,
    //     tokenChange: percentChange(current.totalTokens, previous.totalTokens),
    //     totals: {
    //       sessions: current.sessions,
    //       tokens: current.totalTokens,
    //       models: models.length,
    //     },
    //     usage: buildModelUsage(
    //       currentRows,
    //       createBuckets(window, "2M"),
    //       providerUsers.filter((row) => row.grain === "day"),
    //     ),
    //     weeklyUsage: buildModelUsage(
    //       normalizeStatRows(weekRows).filter((row) => providerMatches(row.provider, provider)),
    //       weekBuckets(latest),
    //       providerUsers.filter((row) => row.grain === "week"),
    //     ),
    //     models: models.map((item) => ({
    //       model: item.model,
    //       provider: item.provider,
    //       author: formatProvider(item.provider),
    //       tokens: item.totalTokens,
    //       share: current.totalTokens > 0 ? round((item.totalTokens / current.totalTokens) * 100, 2) : 0,
    //       slug: modelSlug(item.model),
    //     })),
    //   }
}
// Original TypeScript signature (returns RetentionEntry[]).
pub fn buildRetentionEntries(_rows: Vec<RetentionMetricRow>) {
    // const cohortDates = [...new Set(rows.map((row) => row.cohortDate))].toSorted().slice(-RETENTION_COHORT_WEEKS)
    //   const aggregate = rows
    //     .filter((row) => cohortDates.includes(row.cohortDate))
    //     .reduce<Map<string, Omit<RetentionEntry, "author" | "rate" | "rank">>>((result, row) => {
    //       const current = result.get(row.model)
    //       result.set(row.model, {
    //         model: row.model,
    //         provider: current?.provider ?? row.provider,
    //         eligibleUserWeeks: (current?.eligibleUserWeeks ?? 0) + row.eligibleUsers,
    //         retainedUserWeeks: (current?.retainedUserWeeks ?? 0) + row.retainedUsers,
    //       })
    //       return result
    //     }, new Map())
    //   const entries = [...aggregate.values()].map((item) => ({
    //     ...item,
    //     author: formatProvider(item.provider),
    //     rate: item.eligibleUserWeeks > 0 ? round((item.retainedUserWeeks / item.eligibleUserWeeks) * 100, 1) : 0,
    //   }))
    //   const ranks = new Map(
    //     entries
    //       .filter((item) => item.eligibleUserWeeks >= RETENTION_MIN_ELIGIBLE_USER_WEEKS)
    //       .toSorted(
    //         (a, b) => b.rate - a.rate || b.eligibleUserWeeks - a.eligibleUserWeeks || a.model.localeCompare(b.model),
    //       )
    //       .map((item, index) => [item.model, index + 1]),
    //   )
    //   return entries
    //     .map((item) => ({ ...item, rank: ranks.get(item.model) ?? null }))
    //     .toSorted((a, b) => (a.rank ?? Number.MAX_SAFE_INTEGER) - (b.rank ?? Number.MAX_SAFE_INTEGER))
}
pub fn normalizeStatRows(_rows: Vec<ModelStatMetric>) {
    // const current = new Set(
    //     rows
    //       .filter((row) => row.provider !== "unknown" && !RETIRED_STAT_PROVIDERS.includes(row.provider.toLowerCase()))
    //       .map((row) => [row.periodKey, normalizeTier(row.tier), row.model.toLowerCase(), row.provider].join("\u0000")),
    //   )
    //   // Before cleanup finishes, an old unknown row may coexist with the lab row.
    //   // Only suppress it when the known fallback identifies that same lab.
    //   return rows
    //     .filter(
    //       (row) =>
    //         row.provider !== "unknown" ||
    //         !current.has(
    //           [
    //             row.periodKey,
    //             normalizeTier(row.tier),
    //             row.model.toLowerCase(),
    //             statProvider(row.model, "", "unknown"),
    //           ].join("\u0000"),
    //         ),
    //     )
    //     .flatMap(normalizeStatRow)
}
pub fn modelSlug(_value: String) {
    // return value
    //     .trim()
    //     .toLowerCase()
    //     .replace(/[^a-z0-9]+/g, "-")
    //     .replace(/^-+|-+$/g, "")
    //     .replace(/-{2,}/g, "-")
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"start: string; end: string; segments: { model: string; value: number }[] }
 share: number; tokens: number }[]
}
 total: number; input: number; output: number; cached: number }
 ratio: number; cached: number; uncached: number; total: number }
 cost: number; tokens: number }
 continent: string; tokens: number; share: number; rank: number }
// A model used in the recent window, with the day it first had usage. The site decides which ones are new.
 users: number }[]
}
 tokens: number; share: number }
 users: UsagePoint[]; market: MarketDay[] }
  tokenCost: Record<TokenProduct, TokenCostEntry[]>
  cacheRatio: Record<TokenProduct, CacheRatioEntry[]>
  sessionCost: Record<TokenProduct, SessionCostEntry[]>
  speed: Record<TokenProduct, SpeedEntry[]>
  retention: RetentionEntry[]
  country: CountryEntry[]
  newModels: NewModelCandidate[]
}



const DAY_MS = 86_400_000
const TOKEN_SCALE = 1_000_000
const DOLLARS_PER_MICROCENT = 1 / 100_000_000
const METRIC_MODEL_LIMIT = 10
const RETENTION_MODEL_LIMIT = 15
const RETENTION_MIN_ELIGIBLE_USER_WEEKS = 100
const RETENTION_COHORT_WEEKS = 7
const NEW_MODEL_WINDOW_DAYS = 30
const TOP_MODEL_SEGMENT_LIMIT = 9
// The weekly series also colors this many past leaders that fell out of the past 7 days' top models.
const WEEKLY_PAST_LEADER_LIMIT = 2
const WEEKLY_BUCKETS = 20
const QUERY_CACHE_TTL_MS = 5 * 60 * 1000
const QUERY_CACHE_MAX_ENTRIES = 256
// Preserve the response shape while the public site presents Go and Free as one cohort.
const SITE_PRODUCT = "Go"
const SITE_TIER_PLACEHOLDERS = DATA_SITE_TIERS.map(() => "?").join(", ")
const LEADERBOARD_CHANGE_MIN_MULTIPLE = 10
const months = ["JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC"] as const

type StatMetricRow = Omit<ModelStatMetric, "updatedAt"> & {
  periodStart: number
  updatedAt: number
}
type ProviderUserRow = { grain: string; periodStart: number; tier: string; provider: string; uniqueUsers: number }
type CountryTotalRow = {
  country: string
  continent: string
  tokens: number
  updatedAt: number
}
type DateWindow = { start: number; end: number; previousStart: number; previousEnd: number }
type Bucket = { start: number; end: number; label: string }
type ModelAggregate = {
  model: string
  provider: string
  sessions: number
  uniqueUsers: number
  inputTokens: number
  outputTokens: number
  reasoningTokens: number
  cacheReadTokens: number
  totalTokens: number
  inputCostMicrocents: number
  outputCostMicrocents: number
  totalCostMicrocents: number
  requests: number
  tpsWeightedSum: number
  tpsWeight: number
  ttfbWeightedSum: number
  ttfbWeight: number
}

type RawRow = Record<string, unknown>
type CachedQuery = { expiresAt: number; value: RawRow[] }

const queryCache = new Map<string, CachedQuery>()







// When each model's stats last changed, the same date its page reports as Last-Modified.


async function listModelStats(grain: StatGrain): Promise<ModelStatMetric[]> {
  return (
    await queryRows(
      `select period_key, updated_at, tier, provider, model, sessions, requests, unique_users, input_tokens,
    output_tokens, reasoning_tokens, cache_read_tokens, total_tokens, input_cost_microcents, output_cost_microcents,
    total_cost_microcents, avg_ttfb_ms, avg_output_tps from model_stat where grain = ? and dataset = 'zen' and client = 'all'
    and source = 'all' and tier in (${SITE_TIER_PLACEHOLDERS}) and total_tokens > 0 order by period_key`,
      [grain, ...DATA_SITE_TIERS],
    )
  ).map((row) => ({
    periodKey: stringValue(row.period_key),
    updatedAt: dateValue(row.updated_at),
    tier: stringValue(row.tier),
    provider: stringValue(row.provider),
    model: stringValue(row.model),
    sessions: numberValue(row.sessions),
    requests: numberValue(row.requests),
    uniqueUsers: numberValue(row.unique_users),
    inputTokens: numberValue(row.input_tokens),
    outputTokens: numberValue(row.output_tokens),
    reasoningTokens: numberValue(row.reasoning_tokens),
    cacheReadTokens: numberValue(row.cache_read_tokens),
    totalTokens: numberValue(row.total_tokens),
    inputCostMicrocents: numberValue(row.input_cost_microcents),
    outputCostMicrocents: numberValue(row.output_cost_microcents),
    totalCostMicrocents: numberValue(row.total_cost_microcents),
    avgTtfbMs: nullableNumberValue(row.avg_ttfb_ms),
    avgOutputTps: nullableNumberValue(row.avg_output_tps),
  }))
}

// Distinct users per lab. Summing its models' rows would count people who used several models more than once.
async function listProviderUsers(): Promise<ProviderUserRow[]> {
  return (
    await queryRows(
      `select grain, period_key, tier, provider, unique_users from provider_stat where dataset = 'zen'
    and client = 'all' and source = 'all' and tier in (${SITE_TIER_PLACEHOLDERS})`,
      DATA_SITE_TIERS,
    )
  ).map((row) => ({
    grain: stringValue(row.grain),
    periodStart: periodKeyTime(stringValue(row.period_key)),
    tier: normalizeTier(stringValue(row.tier)),
    provider: stringValue(row.provider),
    uniqueUsers: numberValue(row.unique_users),
  }))
}

async function listCountryTotals(
  window: DateWindow,
  opts?: { provider?: string; model?: string },
): Promise<CountryTotalRow[]> {
  const scope =
    opts?.model && opts.provider
      ? "and provider = ? and model = ?"
      : opts?.model
        ? "and model = ?"
        : "and provider = 'all' and model = 'all'"
  const params = opts?.model && opts.provider ? [opts.provider, opts.model] : opts?.model ? [opts.model] : []
  return (
    await queryRows(
      `select country, max(continent) as continent, sum(total_tokens) as total_tokens, max(updated_at) as updated_at
    from geo_stat where grain = 'day' and dataset = 'zen' and client = 'all' and source = 'all'
    and tier in (${SITE_TIER_PLACEHOLDERS}) ${scope} and period_key >= ? and period_key < ? group by country`,
      [...DATA_SITE_TIERS, ...params, periodKey(window.start), periodKey(window.end)],
    )
  ).map((row) => ({"#;

//! Rust counterpart of the TypeScript module `romacode/packages/data/core/src/domain/inference.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Resource } from "../resource"
//   import type { R2SqlData } from "../r2-sql"
//   import type { CatalogIdentity } from "./catalog-identity"
//   import type { GeoStatAggregate } from "./geo"
//   import type { ModelStatAggregate } from "./model"
//   import {
//   import type { ProviderStatAggregate } from "./provider"
//   import type { RetentionStatAggregate } from "./retention"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum StatDimension {
    Model,
    Provider,
    Geo,
    GeoModel,
}
impl StatDimension {
    pub fn as_str(&self) -> &'static str {
        match self {
            StatDimension::Model => "model",
            StatDimension::Provider => "provider",
            StatDimension::Geo => "geo",
            StatDimension::GeoModel => "geo_model",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StatsQuerySource {
    pub namespace: String,
    pub table: String,
    pub dataset: String,
    pub hiddenModels: Option<Vec<String /* readonly string */>>,
}
pub type RetentionQuery = Vec<String /* { cohortDates: string */>; // original: type RetentionQuery = { cohortDates: string[]
pub type StatPeriod = String /* { grain: StatGrain */; // original: type StatPeriod = { grain: StatGrain
pub type RetentionPeriod = String /* { start: Date */; // original: type RetentionPeriod = { start: Date
pub fn buildStatsQueries(_periodStart: String, _periodEnd: String, _input: StatsQuerySource, _catalog: CatalogIdentity) {
    // return statPeriods(periodStart, periodEnd).flatMap((period) => buildPeriodStatsQueries(period, input, catalog))
}
pub fn buildPeriodStatsQueries(_period: StatPeriod, _input: StatsQuerySource, _catalog: CatalogIdentity) {
    // const source = input ?? defaultSource()
    //   return [buildStatsQuery(period, source, "usage", catalog), buildStatsQuery(period, source, "geo", catalog)]
}
// Original TypeScript signature (returns RetentionQuery[]).
pub fn buildRetentionQueries(_periodStart: String, _periodEnd: String, _input: StatsQuerySource, _catalog: CatalogIdentity) {
    // return retentionPeriods(periodStart, periodEnd).map((period) => buildPeriodRetentionQuery(period, input, catalog))
}
// Original TypeScript signature (returns RetentionQuery).
pub fn buildPeriodRetentionQuery(_period: RetentionPeriod, _input: StatsQuerySource, _catalog: CatalogIdentity) {
    // return {
    //     cohortDates: [period.start.toISOString().slice(0, 10)],
    //     query: buildRetentionQuery([period], input ?? defaultSource(), catalog),
    //   }
}
// Original TypeScript signature (returns ModelStatAggregate[]).
pub fn toModelAggregate(_data: R2SqlData, _catalog: CatalogIdentity) {
    // const model = statModel(data.model, data.provider_model)
    //   const provider = catalog ? data.provider || "unknown" : statProvider(model, data.provider_model, data.provider)
    //   if (!provider) return []
    //
    //   return toStatBaseAggregate(data).flatMap((base) => [
    //     { ...base, provider, model, provider_model: data.provider_model || "" },
    //   ])
}
// Original TypeScript signature (returns ProviderStatAggregate[]).
pub fn toProviderAggregate(_data: R2SqlData, _catalog: CatalogIdentity) {
    // return toStatBaseAggregate(data).flatMap((base) => [
    //     {
    //       ...base,
    //       provider: (catalog ? data.provider : statProvider(data.model, data.provider_model, data.provider)) || "unknown",
    //     },
    //   ])
}
// Original TypeScript signature (returns GeoStatAggregate[]).
pub fn toGeoAggregate(_data: R2SqlData, _catalog: CatalogIdentity) {
    // return toStatBaseAggregate(data).flatMap((base) => [
    //     {
    //       ...base,
    //       provider: (catalog ? data.provider : statProvider(data.model, data.provider_model, data.provider)) || "all",
    //       model: statModel(data.model || "all", data.provider_model),
    //       country: normalizeCountry(data.country),
    //       continent: data.continent || "",
    //     },
    //   ])
}
// Original TypeScript signature (returns RetentionStatAggregate[]).
pub fn toRetentionAggregate(_data: R2SqlData, _catalog: CatalogIdentity) {
    // if (!data.cohort_date || !data.model) return []
    //   return [
    //     {
    //       cohortDate: data.cohort_date,
    //       dataset: data.dataset || Resource.DataSyncConfig.dataset,
    //       tier: data.tier || "all",
    //       provider: (catalog ? data.provider : statProvider(data.model, "", data.provider)) || "unknown",
    //       model: statModel(data.model, undefined),
    //       eligibleUsers: integer(data, "eligible_users"),
    //       retainedUsers: integer(data, "retained_users"),
    //     },
    //   ]
}
pub fn hiddenStatModels() {
    // return Resource.DataHiddenModels.value
    //     .split(",")
    //     .map((model) => model.trim().toLowerCase())
    //     .filter(Boolean)
}
pub fn statPeriods(_periodStart: String, _periodEnd: String) {
    // return [...grainPeriods("week", periodStart, periodEnd), ...grainPeriods("day", periodStart, periodEnd)]
}
// Original TypeScript signature (returns RetentionPeriod[]).
pub fn retentionPeriods(_periodStart: String, _periodEnd: String) {
    // const first = startOfIsoWeek(periodStart)
    //   const completeEnd = startOfIsoWeek(periodEnd)
    //   const count = Math.max(0, Math.floor((completeEnd.getTime() - first.getTime()) / WEEK_MS) - 1)
    //   return Array.from({ length: count }, (_, index) => {
    //     const start = new Date(first.getTime() + index * WEEK_MS)
    //     const end = new Date(start.getTime() + WEEK_MS)
    //     return { start, end, returnStart: end, returnEnd: new Date(end.getTime() + WEEK_MS) }
    //   })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"query: string }
type StatsQueryFamily = "usage" | "geo"

const DAY_MS = 86_400_000
const WEEK_MS = 7 * DAY_MS
// The typed production stream began before the legacy backfill's original end
// boundary. Use one exclusive handoff so the overlapping rows are never counted
// from both sources.
const LIVE_SOURCE_START = "2026-08-11T10:57:48.186Z"
// Go Plus and Go Teams are levels of the Go subscription, but the lake records each as its own product.
const GO_PRODUCTS = ["go", "go-plus", "go-teams"]
// Requests rejected before routing (unknown model, auth, rate limit) never reach an upstream
// and carry no usage. Counting them would publish any requested model name as a stats page.
const ROUTED_ONLY = "attempts > 0"

 key: string; start: Date; end: Date }
 end: Date; returnStart: Date; returnEnd: Date }



// R2 SQL results are cursor-paginated after aggregation. Separate usage and geo
// queries per day/week avoid combining costly distinct user/session aggregates
// with the high-cardinality geo dimensions.




// Bound the user-level joins to one activity week and its return week.
// Combining the entire display window makes full syncs much more expensive.


function defaultSource(): StatsQuerySource {
  return {
    namespace: Resource.R2Sql.namespace,
    table: Resource.R2Sql.table,
    dataset: Resource.DataSyncConfig.dataset,
    hiddenModels: hiddenStatModels(),
  }
}

function buildRetentionQuery(periods: RetentionPeriod[], source: StatsQuerySource, catalog?: CatalogIdentity) {
  const first = periods[0]
  const last = periods.at(-1)!
  const scanStartValue = sqlString(first.start.toISOString())
  const scanEndValue = sqlString(last.returnEnd.toISOString())
  const ingestEndValue = sqlString(new Date(last.returnEnd.getTime() + DAY_MS).toISOString())
  const sourceTable = [source.namespace, source.table].map(sqlIdentifier).join(".")
  const activityWeeks = [
    ...new Map(
      periods.flatMap((period) => [period.start, period.returnStart]).map((date) => [date.toISOString(), date]),
    ).values(),
  ].toSorted((a, b) => a.getTime() - b.getTime())
  const activityWeekSql = `CASE
${activityWeeks
  .map(
    (date) =>
      `      WHEN started_at >= ${sqlString(date.toISOString())} AND started_at < ${sqlString(new Date(date.getTime() + WEEK_MS).toISOString())} THEN ${sqlString(date.toISOString().slice(0, 10))}`,
  )
  .join("\n")}
      ELSE null
    END`
  const cohortDates = periods.map((period) => sqlString(period.start.toISOString().slice(0, 10))).join(", ")
  const returnDates = periods.map((period) => sqlString(period.returnStart.toISOString().slice(0, 10))).join(", ")
  const returnCohortSql = `CASE activity_week
${periods
  .map(
    (period) =>
      `      WHEN ${sqlString(period.returnStart.toISOString().slice(0, 10))} THEN ${sqlString(period.start.toISOString().slice(0, 10))}`,
  )
  .join("\n")}
    END`

  return `
WITH normalized AS (
  SELECT
    ${activityWeekSql} AS activity_week,
    model_requested AS raw_model,
    ${statModelSql("model_requested", "route_model")} AS model,
    COALESCE(NULLIF(route_model, ''), '') AS provider_model,
    COALESCE(NULLIF(provider_id, ''), '') AS raw_provider,
    COALESCE(NULLIF(user_id, ''), NULLIF(workspace_id, ''), NULLIF(service_api_key_id, '')) AS user_key
  FROM ${sourceTable}
  WHERE event_type = 'generation.completed'
    AND source IN ('inference', 'inference-legacy')
    AND (
      (source = 'inference-legacy' AND started_at < ${sqlString(LIVE_SOURCE_START)})
      OR (source = 'inference' AND started_at >= ${sqlString(LIVE_SOURCE_START)})
    )
    AND product IN (${GO_PRODUCTS.map(sqlString).join(", ")})
    AND ${ROUTED_ONLY}
    AND model_requested IS NOT NULL
    AND model_requested <> ''
    AND __ingest_ts >= ${scanStartValue}
    AND __ingest_ts < ${ingestEndValue}
    AND started_at >= ${scanStartValue}
    AND started_at < ${scanEndValue}
), filtered AS (
  SELECT
    activity_week,
    ${statProviderSql("model", "provider_model", "raw_provider", "raw_model", catalog)} AS provider,
    model,
    user_key
  FROM normalized
  WHERE activity_week IS NOT NULL
    AND user_key <> ''
    AND lower(model) NOT IN (${excludedModels(source).map(sqlString).join(", ")})
), model_usage AS (
  SELECT
    activity_week AS cohort_date,
    user_key,
    provider,
    model,
    COUNT(*) AS model_requests
  FROM filtered
  WHERE activity_week IN (${cohortDates})
  GROUP BY activity_week, user_key, provider, model
), user_totals AS (
  SELECT
    cohort_date,
    user_key,
    SUM(model_requests) AS total_requests,
    MAX(model_requests) AS max_model_requests
  FROM model_usage
  GROUP BY cohort_date, user_key
), primary_models AS (
  SELECT model_usage.cohort_date, model_usage.user_key, model_usage.provider, model_usage.model
  FROM model_usage
  INNER JOIN user_totals ON model_usage.cohort_date = user_totals.cohort_date
    AND model_usage.user_key = user_totals.user_key
    AND model_usage.model_requests = user_totals.max_model_requests
  WHERE user_totals.total_requests >= 10
    AND CAST(model_usage.model_requests AS double) / NULLIF(user_totals.total_requests, 0) >= 0.8
), returned AS (
  SELECT
    ${returnCohortSql} AS cohort_date,
    user_key
  FROM filtered
  WHERE activity_week IN (${returnDates})
  GROUP BY ${returnCohortSql}, user_key
)
SELECT
  primary_models.cohort_date,
  ${sqlString(source.dataset)} AS dataset,
  'Go' AS tier,
  primary_models.provider,
  primary_models.model,
  COUNT(*) AS eligible_users,
  SUM(CASE WHEN returned.user_key IS NULL THEN 0 ELSE 1 END) AS retained_users
FROM primary_models
LEFT JOIN returned ON primary_models.user_key = returned.user_key
  AND primary_models.cohort_date = returned.cohort_date
GROUP BY primary_models.cohort_date, primary_models.provider, primary_models.model
LIMIT 10000
`
}

function buildStatsQuery(
  period: StatPeriod,
  source: StatsQuerySource,
  family: StatsQueryFamily,
  catalog?: CatalogIdentity,
) {
  const periodStartValue = sqlString(period.start.toI"#;

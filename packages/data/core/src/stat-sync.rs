//! Rust counterpart of the TypeScript module `romacode/packages/data/core/src/stat-sync.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { DateTime, Effect } from "effect"
//   import { Resource } from "./resource"
//   import { DatabaseError } from "./database"
//   import {
//   import { GeoStatRepo, rowsFromAggregates as geoRowsFromAggregates } from "./domain/geo"
//   import {
//   import { ModelStatRepo, rowsFromAggregates as modelRowsFromAggregates } from "./domain/model"
//   import { statProvider } from "./domain/model-normalization"
//   import { ProviderStatRepo, rowsFromAggregates as providerRowsFromAggregates } from "./domain/provider"
//   import { RetentionStatRepo, rowsFromAggregates as retentionRowsFromAggregates } from "./domain/retention"
//   import type { StatGrain } from "./domain/stat"
//   import { isDeterministicR2SqlError, R2Sql, R2SqlQueryError } from "./r2-sql"
//   import { syncRange } from "./sync-range"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type DataSyncPeriod = String /* { grain: StatGrain */; // original: type DataSyncPeriod = { grain: StatGrain
pub type DataSyncRetentionPeriod = String /* { start: string */; // original: type DataSyncRetentionPeriod = { start: string
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DataSyncPlan {
    pub startedAt: String,
    pub history: bool,
    pub periodStart: String,
    pub periodEnd: String,
    pub catalog: CatalogSnapshot,
    pub periods: Vec<DataSyncPeriod>,
    pub retentionPeriods: Vec<DataSyncRetentionPeriod>,
}
pub type DataSyncResult = String /* { ok: true */; // original: type DataSyncResult = { ok: true
pub type DataSyncError = String /* R2SqlQueryError | DatabaseError | CatalogUnavailableError */; // original: type DataSyncError = R2SqlQueryError | DatabaseError | CatalogUnavailableError
#[derive(Debug, Clone, Default)]
pub struct CatalogUnavailableError {
}

impl CatalogUnavailableError {
    pub fn new() -> Self {
        Default::default()
    }

}
pub const syncData_SOURCE: &str = r#"Effect.fn("StatSync.sync")(function* (options?: { history?: boolean }) {
  const plan = yield* planDataSync(yield* DateTime.nowAsDate, { history: options?.history ?? false })
  const periods = yield* Effect.forEach(plan.periods, (period) => syncStatPeriod(period, plan.catalog), {
    concurrency: 2,
  })
  const cohorts = yield* Effect.forEach(plan.retentionPeriods, (period) => syncRetentionCohort(period, plan.catalog), {
    concurrency: 4,
  })
  yield* Effect.logInfo(
    `data sync complete ${JSON.stringify({
      history: plan.history,
      startedAt: plan.startedAt,
      periodStart: plan.periodStart,
      periodEnd: plan.periodEnd,
      rows: periods.reduce((sum, item) => sum + item.modelRows, 0),
      providerRows: periods.reduce((sum, item) => sum + item.providerRows, 0),
      geoRows: periods.reduce((sum, item) => sum + item.geoRows, 0),
      retentionRows: cohorts.reduce((sum, item) => sum + item.rows, 0),
      stage: Resource.App.stage,
    })}`,
  )
  return {
    ok: true,
    rows: periods.reduce((sum, item) => sum + item.modelRows, 0),
    startedAt: plan.startedAt,
    periodStart: plan.periodStart,
    periodEnd: plan.periodEnd,
  } satisfies DataSyncResult
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const planDataSync_SOURCE: &str = r#"Effect.fn("StatSync.plan")(function* (
  startedAt: Date,
  options: { history: boolean"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const syncStatPeriod_SOURCE: &str = r#"Effect.fn("StatSync.period")(function* (
  period: DataSyncPeriod,
  snapshot: CatalogSnapshot,
) {
  const r2Sql = yield* R2Sql
  const modelStats = yield* ModelStatRepo
  const providerStats = yield* ProviderStatRepo
  const geoStats = yield* GeoStatRepo
  const catalog = fromCatalogSnapshot(snapshot)
  const queries = buildPeriodStatsQueries(
    { grain: period.grain, key: period.key, start: new Date(period.start), end: new Date(period.end) },
    undefined,
    catalog,
  )
  const rows = yield* Effect.forEach(
    queries,
    (query) =>
      r2Sql
        .query(query, STATS_CURSOR)
        .pipe(
          Effect.tapError((error) =>
            Effect.logError(
              `stats query failed ${JSON.stringify({ grain: period.grain, periodKey: period.key, error: error.message })}`,
            ),
          ),
        ),
    { concurrency: "unbounded" },
  ).pipe(Effect.map((batches) => batches.flat()))
  const modelRows = modelRowsFromAggregates(
    rows.filter((row) => row.dimension === "model").flatMap((row) => toModelAggregate(row, catalog)),
  )
  const providerRows = providerRowsFromAggregates(
    rows.filter((row) => row.dimension === "provider").flatMap((row) => toProviderAggregate(row, catalog)),
  )
  const geoRows = geoRowsFromAggregates(
    rows
      .filter((row) => row.dimension === "geo" || row.dimension === "geo_model")
      .flatMap((row) => toGeoAggregate(row, catalog)),
  )

  yield* Effect.all([modelStats.upsert(modelRows), providerStats.upse ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const syncRetentionCohort_SOURCE: &str = r#"Effect.fn("StatSync.retentionCohort")(function* (
  period: DataSyncRetentionPeriod,
  snapshot: CatalogSnapshot,
) {
  const r2Sql = yield* R2Sql
  const retentionStats = yield* RetentionStatRepo
  const catalog = fromCatalogSnapshot(snapshot)
  const item = buildPeriodRetentionQuery(
    {
      start: new Date(period.start),
      end: new Date(period.end),
      returnStart: new Date(period.returnStart),
      returnEnd: new Date(period.returnEnd),
    },
    undefined,
    catalog,
  )
  const rows = retentionRowsFromAggregates(
    (yield* r2Sql
      .query(item.query)
      .pipe(
        Effect.tapError((error) =>
          Effect.logError(
            `retention query failed ${JSON.stringify({ cohortDates: item.cohortDates, error: error.message })}`,
          ),
        ),
      )).flatMap((row) => toRetentionAggregate(row, catalog)),
  )
  // Replace only after the query succeeds, so a failed query keeps the last cohort.
  yield* retentionStats.replace(rows, {
    cohortDates: item.cohortDates,
    dataset: Resource.DataSyncConfig.dataset,
    tier: "Go",
  })

  const result = { cohortDate: item.cohortDates[0]!, rows: rows.length }
  yield* Effect.logInfo(`retention cohort synced ${JSON.stringify(result)}`)
  return result
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn deterministicFailureAsResult(_effect: String /* Effect.Effect<A */, _E: String, _R_: String) {
    // return effect.pipe(
    //     Effect.catchIf(
    //       (error): error is E & R2SqlQueryError => error instanceof R2SqlQueryError,
    //       (error) => (isDeterministicR2SqlError(error) ? Effect.succeed({ failed: error.message }) : Effect.fail(error)),
    //     ),
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Plans cross a Workflow step boundary, so every value is plain JSON.
 key: string; start: string; end: string }
 end: string; returnStart: string; returnEnd: string }
 rows: number; startedAt: string; periodStart: string; periodEnd: string }


const STATS_CURSOR = ["dimension", "tier", "provider", "model", "country"]

// Each stat period and retention cohort is independent: ranks, upserts and
// deletes stay inside one (grain, period_key) or one cohort. A run is one plan
// and one write per period and cohort, so each can be retried on its own.
 loadCatalog?: typeof loadCatalogIdentity },
) {
  const retentionStats = yield* RetentionStatRepo
  const modelStats = yield* ModelStatRepo
  const geoStats = yield* GeoStatRepo
  const range = syncRange(startedAt, options.history)
  const identity = yield* Effect.promise(options.loadCatalog ?? loadCatalogIdentity)
  // Without the catalog every period written would attribute models to
  // "unknown"; fail so the run retries instead.
  if (!identity.catalog) return yield* Effect.fail(new CatalogUnavailableError())
  if (identity.stale) yield* Effect.logWarning("model catalog unavailable; using cached identity")
  const retentionAvailable = yield* retentionStats.available()
  // Period steps only clean the periods they sync, and the site shows weeks older than any run recomputes.
  yield* Effect.all(
    [
      modelStats.deleteModels(Resource.DataSyncConfig.dataset, hiddenStatModels()),
      geoStats.deleteModels(Resource.DataSyncConfig.dataset, hiddenStatModels()),
    ],
    { concurrency: "unbounded", discard: true },
  )
  yield* logRuntimeCheck()

  const plan: DataSyncPlan = {
    startedAt: startedAt.toISOString(),
    history: options.history,
    periodStart: range.periodStart.toISOString(),
    periodEnd: range.periodEnd.toISOString(),
    catalog: toCatalogSnapshot(identity.catalog),
    periods: statPeriods(range.periodStart, range.periodEnd).map((period) => ({
      grain: period.grain,
      key: period.key,
      start: period.start.toISOString(),
      end: period.end.toISOString(),
    })),
    retentionPeriods: retentionAvailable
      ? retentionPeriods(range.retentionStart, range.retentionEnd).map((period) => ({
          start: period.start.toISOString(),
          end: period.end.toISOString(),
          returnStart: period.returnStart.toISOString(),
          returnEnd: period.returnEnd.toISOString(),
        }))
      : [],
  }
  yield* Effect.logInfo(
    `data sync planned ${JSON.stringify({
      history: plan.history,
      periodStart: plan.periodStart,
      periodEnd: plan.periodEnd,
      periods: plan.periods.length,
      retentionPeriods: plan.retentionPeriods.length,
      retentionAvailable,
    })}`,
  )
  return plan
})

// A rejected R2 SQL query fails the same way on every attempt, and each attempt
// repeats its spend. Return the failure as a result so a Workflow step stores it
// instead of retrying, and a replay reads it instead of running the query again.


function logRuntimeCheck() {
  return Effect.logInfo(
    `r2 sql stats runtime check ${JSON.stringify({
      accountId: Resource.R2Sql.accountId,
      bucket: Resource.R2Sql.bucket,
      dataset: Resource.DataSyncConfig.dataset,
      namespace: Resource.R2Sql.namespace,
      table: Resource.R2Sql.table,
      stage: Resource.App.stage,
    })}`,
  )
}"#;

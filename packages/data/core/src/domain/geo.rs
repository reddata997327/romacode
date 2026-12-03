//! Rust counterpart of the TypeScript module `romacode/packages/data/core/src/domain/geo.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { and, asc, eq, inArray, or } from "drizzle-orm"
//   import { Effect, Layer } from "effect"
//   import * as Context from "effect/Context"
//   import { DatabaseError, DrizzleClient } from "../database"
//   import { geoStat } from "../database/schema"
//   import { RETIRED_STAT_MODELS, RETIRED_STAT_PROVIDERS } from "./model-normalization"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type GeoStatRow = String /* typeof geoStat.$inferInsert */; // original: type GeoStatRow = typeof geoStat.$inferInsert
pub type GeoStatAggregate = String /* StatBaseAggregate & {
  provider: string
  model: string
  country: string
  continent: string
} */; // original: type GeoStatAggregate = StatBaseAggregate & {
  provider: string
  model: string
  country: string
  continent: string
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GeoStatMetric {
    pub periodKey: String,
    pub updatedAt: String,
    pub tier: String,
    pub provider: String,
    pub model: String,
    pub country: String,
    pub continent: String,
    pub totalTokens: f64,
}
#[derive(Debug, Clone, Default)]
pub struct GeoStatRepo {
}

impl GeoStatRepo {
    pub fn effect(_GeoStatRepo: String, _Effect_gen_function___: String) {
        // effect(
        //     GeoStatRepo,
        //     Effect.gen(function* () {
        //       const db = yield* DrizzleClient
        //
        //       const listDaily = Effect.fn("GeoStatRepo.listDaily")(function* (opts?: {
        //         readonly provider?: string
        //         readonly model?: string
        //       }) {
        //         const scope =
        //           opts?.model && opts.provider
        //             ? and(eq(geoStat.provider, opts.provider), eq(geoStat.model, opts.model))
        //             : opts?.model
        //               ? eq(geoStat.model, opts.model)
        //               : and(eq(geoStat.provider, "all"), eq(geoStat.model, "all"))
        //         return yield* Effect.tryPromise({
        //           try: () =>
        //             db
        //               .select({
        //                 periodKey: geoStat.period_key,
        //                 updatedAt: geoStat.updated_at,
        //                 tier: geoStat.tier,
        //                 provider: geoStat.provider,
        //                 model: geoStat.model,
        //                 country: geoStat.country,
        //                 continent: geoStat.continent,
        //                 totalTokens: geoStat.total_tokens,
        //               })
        //               .from(geoStat)
        //               .where(
        //                 and(
        //                   eq(geoStat.grain, "day"),
        //                   eq(geoStat.client, "all"),
        //                   eq(geoStat.source, "all"),
        //                   inArray(geoStat.tier, DATA_SITE_TIERS),
        //                   scope,
        //                 ),
        //               )
        //               .orderBy(asc(geoStat.period_key)),
        //           catch: (cause) => DatabaseError.make({ cause }),
        //         })
        //       })
        //
        //       const listByPeriod = Effect.fn("GeoStatRepo.listByPeriod")(function* (opts: {
        //         readonly grain: string
        //         readonly periodKey: string
        //         readonly dataset?: string
        //         readonly tier?: string
        //         readonly client?: string
        //         readonly source?: string
        //         readonly provider?: string
        //         readonly model?: string
        //       }) {
        //         return yield* Effect.tryPromise({
        //           try: () =>
        //             db
        //               .select()
        //               .from(geoStat)
        //               .where(
        //                 and(
        // // ... (truncated 166 lines)
    }
    // Original TypeScript signature (returns and(eq(geoStat.provider, "all"), eq(geoStat.model, "all"))
            return yield* Effect.tryPromise().
    pub fn eq(_geoStat_model: String, _opts_model: String) {
        // eq(geoStat.model, opts.model)
        //               : and(eq(geoStat.provider, "all"), eq(geoStat.model, "all"))
        //         return yield* Effect.tryPromise({
        //           try: () =>
        //             db
        //               .select({
        //                 periodKey: geoStat.period_key,
        //                 updatedAt: geoStat.updated_at,
        //                 tier: geoStat.tier,
        //                 provider: geoStat.provider,
        //                 model: geoStat.model,
        //                 country: geoStat.country,
        //                 continent: geoStat.continent,
        //                 totalTokens: geoStat.total_tokens,
        //               })
        //               .from(geoStat)
        //               .where(
        //                 and(
        //                   eq(geoStat.grain, "day"),
        //                   eq(geoStat.client, "all"),
        //                   eq(geoStat.source, "all"),
        //                   inArray(geoStat.tier, DATA_SITE_TIERS),
        //                   scope,
        //                 ),
        //               )
        //               .orderBy(asc(geoStat.period_key)),
        //           catch: (cause) => DatabaseError.make({ cause }),
    }
    pub fn upsertGeoChunk(_chunk: Vec<GeoStatRow>, _includeUniqueUsers: bool) {
        // upsertGeoChunk(chunk: GeoStatRow[], includeUniqueUsers: boolean) {
        //         return db
        //           .insert(geoStat)
        //           .values(includeUniqueUsers ? chunk : omitUniqueUsers(chunk))
        //           .onDuplicateKeyUpdate({
        //             set: {
        //               continent: inserted("continent"),
        //               sessions: inserted("sessions"),
        //               requests: inserted("requests"),
        //               ...(includeUniqueUsers ? { unique_users: inserted("unique_users") } : {}),
        //               input_tokens: inserted("input_tokens"),
        //               output_tokens: inserted("output_tokens"),
        //               reasoning_tokens: inserted("reasoning_tokens"),
        //               cache_read_tokens: inserted("cache_read_tokens"),
        //               total_tokens: inserted("total_tokens"),
        //               input_cost_microcents: inserted("input_cost_microcents"),
        //               output_cost_microcents: inserted("output_cost_microcents"),
        //               total_cost_microcents: inserted("total_cost_microcents"),
        //               avg_duration_ms: inserted("avg_duration_ms"),
        //               p50_duration_ms: inserted("p50_duration_ms"),
        //               p95_duration_ms: inserted("p95_duration_ms"),
        //               avg_ttfb_ms: inserted("avg_ttfb_ms"),
        //               p50_ttfb_ms: inserted("p50_ttfb_ms"),
        //               p95_ttfb_ms: inserted("p95_ttfb_ms"),
        //               avg_output_tps: inserted("avg_output_tps"),
        //               success_count: inserted("success_count"),
        //               error_count: inserted("error_count"),
        //               sample_count: inserted("sample_count"),
        //               market_share_tokens: inserted("market_share_tokens"),
        //               market_share_requests: inserted("market_share_requests"),
        //               market_share_sessions: inserted("market_share_sessions"),
        //               rank_by_tokens: inserted("rank_by_tokens"),
        //               rank_by_requests: inserted("rank_by_requests"),
        //               rank_by_sessions: inserted("rank_by_sessions"),
        //               rank_by_cost: inserted("rank_by_cost"),
        //             },
        //           })
    }
}
pub fn rowsFromAggregates(_aggregates: Vec<GeoStatAggregate>) {
    // return rankRowsWithMarketShare(
    //     [
    //       ...synthesizeAllTierRows(
    //         collapseRows(aggregates.filter((item) => item.grain === "week").map(toRow), dimensionKey),
    //         dimensionKey,
    //       ),
    //       ...synthesizeAllTierRows(
    //         collapseRows(aggregates.filter((item) => item.grain === "day").map(toRow), dimensionKey),
    //         dimensionKey,
    //       ),
    //     ],
    //     marketShareKey,
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export declare namespace GeoStatRepo {
  export interface Service {
    readonly listDaily: (opts?: {
      readonly provider?: string
      readonly model?: string
    }) => Effect.Effect<GeoStatMetric[], DatabaseError>
    readonly listByPeriod: (opts: {
      readonly grain: string
      readonly periodKey: string
      readonly dataset?: string
      readonly tier?: string
      readonly client?: string
      readonly source?: string
      readonly provider?: string
      readonly model?: string
    }) => Effect.Effect<GeoStatRow[], DatabaseError>
    readonly upsert: (rows: GeoStatRow[]) => Effect.Effect<void, DatabaseError>
    readonly deleteRetiredDimensions: (
      scope: StatPeriodScope,
      hiddenModels: readonly string[],
    ) => Effect.Effect<void, DatabaseError>
    readonly deleteUnknownDimensions: (rows: GeoStatRow[]) => Effect.Effect<void, DatabaseError>
    readonly deleteModels: (dataset: string, models: readonly string[]) => Effect.Effect<void, DatabaseError>
  }
}





function toRow(data: GeoStatAggregate): GeoStatRow {
  return {
    ...toStatBaseRow(data),
    provider: data.provider,
    model: data.model,
    country: data.country,
    continent: data.continent,
  }
}

function dimensionKey(row: GeoStatRow) {
  return [row.provider, row.model, row.country].join("\u0000")
}

function marketShareKey(row: GeoStatRow) {
  return [statPeriodKey(row), row.provider, row.model].join("\u0000")
}"#;

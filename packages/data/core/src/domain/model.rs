//! Rust counterpart of the TypeScript module `romacode/packages/data/core/src/domain/model.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { and, asc, eq, inArray, or } from "drizzle-orm"
//   import { Effect, Layer } from "effect"
//   import * as Context from "effect/Context"
//   import { DatabaseError, DrizzleClient } from "../database"
//   import { modelStat } from "../database/schema"
//   import { RETIRED_STAT_MODELS, RETIRED_STAT_PROVIDERS } from "./model-normalization"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ModelStatRow = String /* typeof modelStat.$inferInsert */; // original: type ModelStatRow = typeof modelStat.$inferInsert
pub type ModelStatAggregate = String /* StatBaseAggregate & { provider: string */; // original: type ModelStatAggregate = StatBaseAggregate & { provider: string
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelStatMetric {
    pub periodKey: String,
    pub updatedAt: String,
    pub tier: String,
    pub provider: String,
    pub model: String,
    pub sessions: f64,
    pub uniqueUsers: f64,
    pub inputTokens: f64,
    pub outputTokens: f64,
    pub reasoningTokens: f64,
    pub cacheReadTokens: f64,
    pub totalTokens: f64,
    pub inputCostMicrocents: f64,
    pub outputCostMicrocents: f64,
    pub totalCostMicrocents: f64,
    pub requests: Option<f64>,
    pub avgTtfbMs: Option<String /* number | null */>,
    pub avgOutputTps: Option<String /* number | null */>,
}
#[derive(Debug, Clone, Default)]
pub struct ModelStatRepo {
}

impl ModelStatRepo {
    pub fn effect(_ModelStatRepo: String, _Effect_gen_function___: String) {
        // effect(
        //     ModelStatRepo,
        //     Effect.gen(function* () {
        //       const db = yield* DrizzleClient
        //
        //       const listDaily = Effect.fn("ModelStatRepo.listDaily")(function* () {
        //         return yield* Effect.tryPromise({
        //           try: () =>
        //             withUniqueUsersFallback(async (includeUniqueUsers) => {
        //               if (includeUniqueUsers)
        //                 return await db
        //                   .select({
        //                     periodKey: modelStat.period_key,
        //                     updatedAt: modelStat.updated_at,
        //                     tier: modelStat.tier,
        //                     provider: modelStat.provider,
        //                     model: modelStat.model,
        //                     sessions: modelStat.sessions,
        //                     uniqueUsers: modelStat.unique_users,
        //                     inputTokens: modelStat.input_tokens,
        //                     outputTokens: modelStat.output_tokens,
        //                     reasoningTokens: modelStat.reasoning_tokens,
        //                     cacheReadTokens: modelStat.cache_read_tokens,
        //                     totalTokens: modelStat.total_tokens,
        //                     inputCostMicrocents: modelStat.input_cost_microcents,
        //                     outputCostMicrocents: modelStat.output_cost_microcents,
        //                     totalCostMicrocents: modelStat.total_cost_microcents,
        //                   })
        //                   .from(modelStat)
        //                   .where(modelDailyScope())
        //                   .orderBy(asc(modelStat.period_key))
        //
        //               return (
        //                 await db
        //                   .select({
        //                     periodKey: modelStat.period_key,
        //                     updatedAt: modelStat.updated_at,
        //                     tier: modelStat.tier,
        //                     provider: modelStat.provider,
        //                     model: modelStat.model,
        //                     sessions: modelStat.sessions,
        //                     inputTokens: modelStat.input_tokens,
        //                     outputTokens: modelStat.output_tokens,
        //                     reasoningTokens: modelStat.reasoning_tokens,
        //                     cacheReadTokens: modelStat.cache_read_tokens,
        //                     totalTokens: modelStat.total_tokens,
        //                     inputCostMicrocents: modelStat.input_cost_microcents,
        //                     outputCostMicrocents: modelStat.output_cost_microcents,
        //                     totalCostMicrocents: modelStat.total_cost_microcents,
        //                   })
        //                   .from(modelStat)
        //                   .where(modelDailyScope())
        //                   .orderBy(asc(modelStat.period_key))
        //               ).map((row) => ({ ...row, uniqueUsers: 0 }))
        //             }),
        //           catch: (cause) => DatabaseError.make({ cause }),
        //         })
        //       })
        //
        //       const upsert = Effect.fn("ModelStatRepo.upsert")(function* (rows: ModelStatRow[]) {
        // // ... (truncated 142 lines)
    }
    pub fn upsertModelChunk(_chunk: Vec<ModelStatRow>, _includeUniqueUsers: bool) {
        // upsertModelChunk(chunk: ModelStatRow[], includeUniqueUsers: boolean) {
        //         return db
        //           .insert(modelStat)
        //           .values(includeUniqueUsers ? chunk : omitUniqueUsers(chunk))
        //           .onDuplicateKeyUpdate({
        //             set: {
        //               provider_model: inserted("provider_model"),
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
        //               rank_by_tokens: inserted("rank_by_tokens"),
        //               rank_by_requests: inserted("rank_by_requests"),
        //               rank_by_cost: inserted("rank_by_cost"),
        //             },
        //           })
    }
}
pub fn rowsFromAggregates(_aggregates: Vec<ModelStatAggregate>) {
    // return rankRows([
    //     ...synthesizeAllTierRows(
    //       collapseRows(aggregates.filter((item) => item.grain === "week").map(toRow), dimensionKey),
    //       dimensionKey,
    //     ),
    //     ...synthesizeAllTierRows(
    //       collapseRows(aggregates.filter((item) => item.grain === "day").map(toRow), dimensionKey),
    //       dimensionKey,
    //     ),
    //   ])
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"model: string; provider_model: string }

export declare namespace ModelStatRepo {
  export interface Service {
    readonly listDaily: () => Effect.Effect<ModelStatMetric[], DatabaseError>
    readonly upsert: (rows: ModelStatRow[]) => Effect.Effect<void, DatabaseError>
    readonly deleteRetiredDimensions: (
      scope: StatPeriodScope,
      hiddenModels: readonly string[],
    ) => Effect.Effect<void, DatabaseError>
    readonly deleteUnknownDimensions: (rows: ModelStatRow[]) => Effect.Effect<void, DatabaseError>
    readonly deleteModels: (dataset: string, models: readonly string[]) => Effect.Effect<void, DatabaseError>
  }
}



function modelDailyScope() {
  return and(
    eq(modelStat.grain, "day"),
    eq(modelStat.client, "all"),
    eq(modelStat.source, "all"),
    inArray(modelStat.tier, DATA_SITE_TIERS),
  )
}



function toRow(data: ModelStatAggregate): ModelStatRow {
  return {
    ...toStatBaseRow(data),
    provider: data.provider,
    model: data.model,
    provider_model: data.provider_model,
  }
}

function rankRows(rows: ModelStatRow[]) {
  return Object.values(
    rows.reduce<Record<string, ModelStatRow[]>>((result, row) => {
      const key = statPeriodKey(row)
      ;(result[key] ??= []).push(row)
      return result
    }, {}),
  ).flatMap((group) => {
    const tokenRanks = rankBy(group, (row) => row.total_tokens ?? 0)
    const requestRanks = rankBy(group, (row) => row.requests ?? 0)
    const costRanks = rankBy(group, (row) => row.total_cost_microcents ?? 0)
    return group.map((row) => ({
      ...row,
      rank_by_tokens: tokenRanks.get(row) ?? null,
      rank_by_requests: requestRanks.get(row) ?? null,
      rank_by_cost: costRanks.get(row) ?? null,
    }))
  })
}

function dimensionKey(row: ModelStatRow) {
  return [row.provider, row.model].join("\u0000")
}"#;

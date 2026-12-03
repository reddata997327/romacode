//! Rust counterpart of the TypeScript module `romacode/packages/data/core/src/domain/retention.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { and, eq, inArray } from "drizzle-orm"
//   import { Context, Effect, Layer } from "effect"
//   import { DatabaseError, DrizzleClient } from "../database"
//   import { modelRetention } from "../database/schema"
//   import { chunks, UPSERT_CHUNK_SIZE } from "./stat"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type RetentionStatRow = String /* typeof modelRetention.$inferInsert */; // original: type RetentionStatRow = typeof modelRetention.$inferInsert
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RetentionStatAggregate {
    pub cohortDate: String,
    pub dataset: String,
    pub tier: String,
    pub provider: String,
    pub model: String,
    pub eligibleUsers: f64,
    pub retainedUsers: f64,
}
#[derive(Debug, Clone, Default)]
pub struct RetentionStatRepo {
}

impl RetentionStatRepo {
    pub fn effect(_RetentionStatRepo: String, _Effect_gen_function___: String) {
        // effect(
        //     RetentionStatRepo,
        //     Effect.gen(function* () {
        //       const db = yield* DrizzleClient
        //
        //       const available = Effect.fn("RetentionStatRepo.available")(function* () {
        //         return yield* Effect.tryPromise({
        //           try: async () => {
        //             try {
        //               await db.select({ id: modelRetention.id }).from(modelRetention).limit(1)
        //               return true
        //             } catch (cause) {
        //               if (isMissingRetentionTable(cause)) return false
        //               throw cause
        //             }
        //           },
        //           catch: (cause) => DatabaseError.make({ cause }),
        //         })
        //       })
        //
        //       const replace = Effect.fn("RetentionStatRepo.replace")(function* (
        //         rows: RetentionStatRow[],
        //         scope: { cohortDates: string[]; dataset: string; tier: string },
        //       ) {
        //         if (scope.cohortDates.length === 0) return
        //
        //         // Readers never see a cohort emptied by an interrupted replace.
        //         yield* Effect.tryPromise({
        //           try: () =>
        //             db.transaction(async (tx) => {
        //               await tx
        //                 .delete(modelRetention)
        //                 .where(
        //                   and(
        //                     inArray(modelRetention.cohort_date, scope.cohortDates),
        //                     eq(modelRetention.dataset, scope.dataset),
        //                     eq(modelRetention.tier, scope.tier),
        //                   ),
        //                 )
        //               for (const chunk of chunks(rows, UPSERT_CHUNK_SIZE)) await tx.insert(modelRetention).values(chunk)
        //             }),
        //           catch: (cause) => DatabaseError.make({ cause }),
        //         })
        //       })
        //
        //       return RetentionStatRepo.of({ available, replace })
    }
}
// Original TypeScript signature (returns RetentionStatRow[]).
pub fn rowsFromAggregates(_aggregates: Vec<RetentionStatAggregate>) {
    // return aggregates.map((row) => ({
    //     cohort_date: row.cohortDate,
    //     dataset: row.dataset,
    //     tier: row.tier,
    //     provider: row.provider,
    //     model: row.model,
    //     eligible_users: row.eligibleUsers,
    //     retained_users: row.retainedUsers,
    //   }))
}
// Original TypeScript signature (returns boolean).
pub fn isMissingRetentionTable(_cause: String) {
    // const text = errorText(cause).toLowerCase()
    //   return text.includes("model_retention") && text.includes("exist")
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export declare namespace RetentionStatRepo {
  export interface Service {
    readonly available: () => Effect.Effect<boolean, DatabaseError>
    readonly replace: (
      rows: RetentionStatRow[],
      scope: { cohortDates: string[]; dataset: string; tier: string },
    ) => Effect.Effect<void, DatabaseError>
  }
}







function errorText(cause: unknown): string {
  if (cause instanceof Error) return `${cause.message} ${errorText((cause as { cause?: unknown }).cause)}`
  if (typeof cause === "object" && cause)
    return Object.values(cause as Record<string, unknown>)
      .map(errorText)
      .join(" ")
  return String(cause)
}"#;

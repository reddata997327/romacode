//! Rust counterpart of the TypeScript module `romacode/packages/data/core/src/domain/stat.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { sql } from "drizzle-orm"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const UPSERT_CHUNK_SIZE: i64 = 500;
pub const DATA_SITE_TIERS: Vec<&str> = vec!["Go", "go", "Free", "free"];
#[derive(Debug, Clone, PartialEq)]
pub enum StatGrain {
    Day,
    Week,
}
impl StatGrain {
    pub fn as_str(&self) -> &'static str {
        match self {
            StatGrain::Day => "day",
            StatGrain::Week => "week",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StatBaseAggregate {
    pub grain: StatGrain,
    pub period_key: String,
    pub dataset: String,
    pub tier: String,
    pub sessions: f64,
    pub requests: f64,
    pub unique_users: f64,
    pub input_tokens: f64,
    pub output_tokens: f64,
    pub reasoning_tokens: f64,
    pub cache_read_tokens: f64,
    pub total_tokens: f64,
    pub input_cost_microcents: f64,
    pub output_cost_microcents: f64,
    pub total_cost_microcents: f64,
    pub avg_duration_ms: String /* number | null */,
    pub p50_duration_ms: String /* number | null */,
    pub p95_duration_ms: String /* number | null */,
    pub avg_ttfb_ms: String /* number | null */,
    pub p50_ttfb_ms: String /* number | null */,
    pub p95_ttfb_ms: String /* number | null */,
    pub avg_output_tps: String /* number | null */,
    pub success_count: f64,
    pub error_count: f64,
    pub sample_count: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StatBaseRow {
    pub grain: String,
    pub period_key: String,
    pub dataset: Option<String>,
    pub tier: Option<String>,
    pub client: Option<String>,
    pub source: Option<String>,
    pub sessions: Option<f64>,
    pub requests: Option<f64>,
    pub unique_users: Option<f64>,
    pub input_tokens: Option<f64>,
    pub output_tokens: Option<f64>,
    pub reasoning_tokens: Option<f64>,
    pub cache_read_tokens: Option<f64>,
    pub total_tokens: Option<f64>,
    pub input_cost_microcents: Option<f64>,
    pub output_cost_microcents: Option<f64>,
    pub total_cost_microcents: Option<f64>,
    pub avg_duration_ms: Option<String /* number | null */>,
    pub p50_duration_ms: Option<String /* number | null */>,
    pub p95_duration_ms: Option<String /* number | null */>,
    pub avg_ttfb_ms: Option<String /* number | null */>,
    pub p50_ttfb_ms: Option<String /* number | null */>,
    pub p95_ttfb_ms: Option<String /* number | null */>,
    pub avg_output_tps: Option<String /* number | null */>,
    pub success_count: Option<f64>,
    pub error_count: Option<f64>,
    pub sample_count: Option<f64>,
}
pub fn toStatBaseRow(_data: StatBaseAggregate) {
    // return {
    //     grain: data.grain,
    //     period_key: data.period_key,
    //     dataset: data.dataset,
    //     tier: data.tier,
    //     client: "all",
    //     source: "all",
    //     sessions: data.sessions,
    //     requests: data.requests,
    //     unique_users: data.unique_users,
    //     input_tokens: data.input_tokens,
    //     output_tokens: data.output_tokens,
    //     reasoning_tokens: data.reasoning_tokens,
    //     cache_read_tokens: data.cache_read_tokens,
    //     total_tokens: data.total_tokens,
    //     input_cost_microcents: data.input_cost_microcents,
    //     output_cost_microcents: data.output_cost_microcents,
    //     total_cost_microcents: data.total_cost_microcents,
    //     avg_duration_ms: data.avg_duration_ms,
    //     p50_duration_ms: data.p50_duration_ms,
    //     p95_duration_ms: data.p95_duration_ms,
    //     avg_ttfb_ms: data.avg_ttfb_ms,
    //     p50_ttfb_ms: data.p50_ttfb_ms,
    //     p95_ttfb_ms: data.p95_ttfb_ms,
    //     avg_output_tps: data.avg_output_tps,
    //     success_count: data.success_count,
    //     error_count: data.error_count,
    //     sample_count: data.sample_count,
    //   }
}
pub fn synthesizeAllTierRows(_rows: Vec<T>, _dimensionKey: String /* (row: T) => string */) {
    // return [
    //     ...rows,
    //     ...Object.values(
    //       rows.reduce<Record<string, T>>((result, row) => {
    //         const key = [row.grain, row.period_key, row.dataset, row.client, row.source, dimensionKey(row)].join("\u0000")
    //         result[key] = result[key] ? combineRows(result[key], row) : { ...row, tier: "all" }
    //         return result
    //       }, {}),
    //     ),
    //   ]
}
pub fn collapseRows(_rows: Vec<T>, _dimensionKey: String /* (row: T) => string */) {
    // return Object.values(
    //     rows.reduce<Record<string, T>>((result, row) => {
    //       const key = [row.grain, row.period_key, row.dataset, row.tier, row.client, row.source, dimensionKey(row)].join(
    //         "\u0000",
    //       )
    //       result[key] = result[key] ? combineRows(result[key], row) : row
    //       return result
    //     }, {}),
    //   )
}
// Original TypeScript signature (returns T).
pub fn combineRows(_left: T, _right: T) {
    // return {
    //     ...left,
    //     sessions: (left.sessions ?? 0) + (right.sessions ?? 0),
    //     requests: (left.requests ?? 0) + (right.requests ?? 0),
    //     unique_users: (left.unique_users ?? 0) + (right.unique_users ?? 0),
    //     input_tokens: (left.input_tokens ?? 0) + (right.input_tokens ?? 0),
    //     output_tokens: (left.output_tokens ?? 0) + (right.output_tokens ?? 0),
    //     reasoning_tokens: (left.reasoning_tokens ?? 0) + (right.reasoning_tokens ?? 0),
    //     cache_read_tokens: (left.cache_read_tokens ?? 0) + (right.cache_read_tokens ?? 0),
    //     total_tokens: (left.total_tokens ?? 0) + (right.total_tokens ?? 0),
    //     input_cost_microcents: (left.input_cost_microcents ?? 0) + (right.input_cost_microcents ?? 0),
    //     output_cost_microcents: (left.output_cost_microcents ?? 0) + (right.output_cost_microcents ?? 0),
    //     total_cost_microcents: (left.total_cost_microcents ?? 0) + (right.total_cost_microcents ?? 0),
    //     avg_duration_ms: weightedAverage(left.avg_duration_ms, left.requests, right.avg_duration_ms, right.requests),
    //     p50_duration_ms: null,
    //     p95_duration_ms: null,
    //     avg_ttfb_ms: weightedAverage(left.avg_ttfb_ms, left.requests, right.avg_ttfb_ms, right.requests),
    //     p50_ttfb_ms: null,
    //     p95_ttfb_ms: null,
    //     avg_output_tps: weightedAverage(left.avg_output_tps, left.requests, right.avg_output_tps, right.requests),
    //     success_count: (left.success_count ?? 0) + (right.success_count ?? 0),
    //     error_count: (left.error_count ?? 0) + (right.error_count ?? 0),
    //     sample_count: (left.sample_count ?? 0) + (right.sample_count ?? 0),
    //   }
}
// Original TypeScript signature (returns boolean).
pub fn isMissingUniqueUsersColumn(_cause: String) {
    // return errorText(cause).includes("Unknown column 'unique_users'")
}
// Original TypeScript signature (async in the original).
pub fn withUniqueUsersFallback(_write: String /* (includeUniqueUsers: boolean) => Promise<T> */) {
    // try {
    //     return await write(true)
    //   } catch (cause) {
    //     if (!isMissingUniqueUsersColumn(cause)) throw cause
    //     return write(false)
    //   }
}
pub fn omitUniqueUsers(_rows: Vec<T>) {
    // return rows.map((row) => {
    //     const result = { ...row }
    //     delete result.unique_users
    //     return result
    //   })
}
pub fn statPeriodKey(_row: StatBaseRow) {
    // return [row.grain, row.period_key, row.dataset, row.tier, row.client, row.source].join("\u0000")
}
pub type StatPeriodScope = String /* { grain: StatGrain */; // original: type StatPeriodScope = { grain: StatGrain
pub fn statRowScope(_rows: Vec<StatBaseRow>) {
    // if (rows.length === 0) return
    //   return {
    //     grains: unique(rows.map((row) => row.grain)),
    //     periodKeys: unique(rows.map((row) => row.period_key)),
    //     datasets: unique(rows.map((row) => row.dataset ?? "all")),
    //     clients: unique(rows.map((row) => row.client ?? "all")),
    //     sources: unique(rows.map((row) => row.source ?? "all")),
    //   }
}
pub fn periodKeyFor(_grain: StatGrain, _periodStart: String) {
    // if (grain === "week") return isoWeekId(periodStart)
    //   return utcDateId(periodStart)
}
pub fn startOfUtcDay(_value: String) {
    // return new Date(Date.UTC(value.getUTCFullYear(), value.getUTCMonth(), value.getUTCDate()))
}
pub fn startOfIsoWeek(_value: String) {
    // return new Date(
    //     Date.UTC(value.getUTCFullYear(), value.getUTCMonth(), value.getUTCDate() - (value.getUTCDay() || 7) + 1),
    //   )
}
pub fn isoWeekId(_value: String) {
    // const thursday = new Date(
    //     Date.UTC(value.getUTCFullYear(), value.getUTCMonth(), value.getUTCDate() + 4 - (value.getUTCDay() || 7)),
    //   )
    //   return `${thursday.getUTCFullYear()}-W${String(Math.ceil(((thursday.getTime() - Date.UTC(thursday.getUTCFullYear(), 0, 1)) / DAY_MS + 1) / 7)).padStart(2, "0")}`
}
pub fn rankBy(_rows: Vec<T>, _value: String /* (row: T) => number */) {
    // return new Map(rows.toSorted((a, b) => value(b) - value(a)).map((row, index) => [row, index + 1]))
}
pub fn rankRowsWithMarketShare(_rows: Vec<T>, _groupKey: String /* (row: T) => string = statPeriodKey */) {
    // return Object.values(
    //     rows.reduce<Record<string, T[]>>((result, row) => {
    //       const key = groupKey(row)
    //       ;(result[key] ??= []).push(row)
    //       return result
    //     }, {}),
    //   ).flatMap((group) => {
    //     const tokens = group.reduce((sum, row) => sum + (row.total_tokens ?? 0), 0)
    //     const requests = group.reduce((sum, row) => sum + (row.requests ?? 0), 0)
    //     const sessions = group.reduce((sum, row) => sum + (row.sessions ?? 0), 0)
    //     const tokenRanks = rankBy(group, (row) => row.total_tokens ?? 0)
    //     const requestRanks = rankBy(group, (row) => row.requests ?? 0)
    //     const sessionRanks = rankBy(group, (row) => row.sessions ?? 0)
    //     const costRanks = rankBy(group, (row) => row.total_cost_microcents ?? 0)
    //     return group.map((row) => ({
    //       ...row,
    //       market_share_tokens: share(row.total_tokens, tokens),
    //       market_share_requests: share(row.requests, requests),
    //       market_share_sessions: share(row.sessions, sessions),
    //       rank_by_tokens: tokenRanks.get(row) ?? null,
    //       rank_by_requests: requestRanks.get(row) ?? null,
    //       rank_by_sessions: sessionRanks.get(row) ?? null,
    //       rank_by_cost: costRanks.get(row) ?? null,
    //     }))
    //   })
}
pub fn share(_value: String /* number | null */, _total: f64) {
    // if (total <= 0) return null
    //   return Number(((value ?? 0) / total).toFixed(6))
}
pub fn chunks(_items: Vec<T>, _size: f64) {
    // return Array.from({ length: Math.ceil(items.length / size) }, (_, index) =>
    //     items.slice(index * size, (index + 1) * size),
    //   )
}
pub fn inserted(_column: String) {
    // return sql.raw(`values(\`${column}\`)`)
}
pub fn weightedAverage(_left: String /* number | null */, _leftWeight___0: String, _right: String /* number | null */, _rightWeight___0: String) {
    // const totalWeight =
    //     (left === null || left === undefined ? 0 : leftWeight) + (right === null || right === undefined ? 0 : rightWeight)
    //   if (totalWeight === 0) return null
    //   return Number((((left ?? 0) * leftWeight + (right ?? 0) * rightWeight) / totalWeight).toFixed(2))
}
pub fn normalizeTier(_value: String) {
    // const normalized = value.toLowerCase()
    //   if (normalized === "paid" || normalized === "zen") return "Zen"
    //   if (normalized === "go") return "Go"
    //   if (normalized === "free") return "Free"
    //   if (normalized === "enterprise") return "Enterprise"
    //   if (normalized === "all") return "all"
    //   return value
}
pub fn normalizeCountry(_value: String) {
    // if (!value || value.length !== 2) return "ZZ"
    //   return value.toUpperCase()
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const DAY_MS = 86_400_000

















// One synced period. The sync writes only the all-client, all-source rows.
 periodKey: string; dataset: string }











function utcDateId(value: Date) {
  return `${value.getUTCFullYear()}-${String(value.getUTCMonth() + 1).padStart(2, "0")}-${String(value.getUTCDate()).padStart(2, "0")}`
}









function unique(values: string[]) {
  return [...new Set(values)]
}



function errorText(cause: unknown): string {
  if (cause instanceof Error) return `${cause.message} ${errorText((cause as { cause?: unknown }).cause)}`
  if (typeof cause === "object" && cause)
    return Object.values(cause as Record<string, unknown>)
      .map(errorText)
      .join(" ")
  return String(cause)
}"#;

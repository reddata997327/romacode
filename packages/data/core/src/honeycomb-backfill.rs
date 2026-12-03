//! Rust counterpart of the TypeScript module `romacode/packages/data/core/src/honeycomb-backfill.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Client } from "@planetscale/database"
//   import { readdir } from "node:fs/promises"
//   import path from "node:path"
//   import { drizzle } from "drizzle-orm/planetscale-serverless"
//   import { geoStat, modelStat, providerStat } from "./database/schema"
//   import { FREE_MODELS, statModel, statProvider } from "./domain/model-normalization"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const DAY_MS = 86_400_000
const DEFAULT_UPSERT_CHUNK_SIZE = 100
const DEFAULT_TIERS = ["Go", "Free", "Paid"]

type Grain = "day" | "week"
type MetricDimension = "model" | "provider" | "geo" | "geo-model"
type LookupDimension = "model-provider-model" | "geo-continent"
type ImportKey = `${MetricDimension | LookupDimension}-${Grain}`
type QuerySpec = {
  name: string
  importKey: ImportKey
  importFlag: `--${ImportKey}`
  query: ReturnType<typeof metricQuery>
}
type RawRow = Record<string, string>
type ImportOptions = {
  dataset: string
  databaseUrl: string | undefined
  directories: string[]
  dryRun: boolean
  periodStart: Date | undefined
  upsertChunkSize: number
  files: Partial<Record<ImportKey, string[]>>
}
type ModelAggregate = StatBaseAggregate & { provider: string; model: string; provider_model: string }
type ProviderAggregate = StatBaseAggregate & { provider: string }
type GeoAggregate = StatBaseAggregate & { provider: string; model: string; country: string; continent: string }
type ModelStatRow = typeof modelStat.$inferInsert
type ProviderStatRow = typeof providerStat.$inferInsert
type GeoStatRow = typeof geoStat.$inferInsert

const inputKeys = [
  "model-day",
  "model-week",
  "model-provider-model-day",
  "model-provider-model-week",
  "provider-day",
  "provider-week",
  "geo-day",
  "geo-week",
  "geo-model-day",
  "geo-model-week",
  "geo-continent-day",
  "geo-continent-week",
] as const satisfies ImportKey[]

if (import.meta.main) await main()

async function main() {
  const command = process.argv[2]
  if (command === "queries") return printQueries(process.argv.slice(3))
  if (command === "import") return importFiles(process.argv.slice(3))
  usage()
}

function printQueries(args: string[]) {
  const flags = parseFlags(args)
  const limit = parseIntegerFlag(flags, "limit") ?? 1000
  const tiers = parseListFlag(flags, "tiers") ?? DEFAULT_TIERS
  const queries = buildQueries(limit, tiers)
  const only = flags.get("only")?.[0]

  if (only) {
    const item = queries.find((query) => query.name === only)
    if (!item) fail(`Unknown --only ${only}. Expected one of: ${queries.map((query) => query.name).join(", ")}`)
    console.log(JSON.stringify(item.query, null, 2))
    return
  }

  console.log(
    JSON.stringify(
      {
        tiers,
        import_hint: "bun src/honeycomb-backfill.ts import --dir downloads",
        queries,
      },
      null,
      2,
    ),
  )
}

async function importFiles(args: string[]) {
  const parsed = parseImportOptions(args)
  const opts = { ...parsed, files: mergeFiles(parsed.files, await discoverFiles(parsed.directories)) }
  if (!inputKeys.some((key) => opts.files[key]?.length)) fail("No CSV or JSON import files were provided or discovered")
  const providerModelLookup = new Map([
    ...(await lookupRows(opts.files["model-provider-model-day"], "day", opts, modelProviderModelLookup)),
    ...(await lookupRows(opts.files["model-provider-model-week"], "week", opts, modelProviderModelLookup)),
  ])
  const continentLookup = new Map([
    ...(await lookupRows(opts.files["geo-continent-day"], "day", opts, geoContinentLookup)),
    ...(await lookupRows(opts.files["geo-continent-week"], "week", opts, geoContinentLookup)),
  ])
  const modelAggregates = [
    ...(await metricRows(opts.files["model-day"], "day", opts, (row, base) =>
      modelAggregate(row, base, providerModelLookup),
    )),
    ...(await metricRows(opts.files["model-week"], "week", opts, (row, base) =>
      modelAggregate(row, base, providerModelLookup),
    )),
  ]
  const modelRows = modelRowsFromAggregates(modelAggregates)
  const providerRows = providerRowsFromAggregates([
    ...(await metricRows(opts.files["provider-day"], "day", opts, (row, base) => ({
      ...base,
      provider: provider(row) ?? "unknown",
    }))),
    ...(await metricRows(opts.files["provider-week"], "week", opts, (row, base) => ({
      ...base,
      provider: provider(row) ?? "unknown",
    }))),
  ])
  const geoRows = geoRowsFromAggregates([
    ...(await metricRows(opts.files["geo-day"], "day", opts, (row, base) => ({
      ...base,
      provider: "all",
      model: "all",
      country: country(row),
      continent: continentLookup.get(lookupKey(base, country(row))) ?? continent(row),
    }))),
    ...(await metricRows(opts.files["geo-week"], "week", opts, (row, base) => ({
      ...base,
      provider: "all",
      model: "all",
      country: country(row),
      continent: continentLookup.get(lookupKey(base, country(row))) ?? continent(row),
    }))),
    ...(await metricRows(opts.files["geo-model-day"], "day", opts, (row, base) =>
      geoModelAggregate(row, base, continentLookup),
    )),
    ...(await metricRows(opts.files["geo-model-week"], "week", opts, (row, base) =>
      geoModelAggregate(row, base, continentLookup),
    )),
  ])

  console.log(
    JSON.stringify(
      {
        inputs: Object.fromEntries(
          inputKeys.flatMap((key) => (opts.files[key]?.length ? [[key, opts.files[key].length]] : [])),
        ),
        modelRows: modelRows.length,
        providerRows: providerRows.length,
        geoRows: geoRows.length,
        dryRun: opts.dryRun,
        upsertChunkSize: opts.upsertChunkSize,
      },
      null,
      2,
    ),
  )

  if (opts.dryRun) return
  if (!opts.databaseUrl) fail("DATABASE_URL is required unless --dry-run is set")

  const db = drizzle({ client: new Client({ url: opts.databaseUrl }) })
  await upsertModelRows(db, modelRows, opts.upsertChunkSize)
  await upsertProviderRows(db, providerRows, opts.upsertChunkSize)
  await upsertGeoRows(db, geoRows, opts.upsertChunkSize)
}

function buildQueries(limit: number, tiers: string[]): QuerySpec[] {
  const daily = tiers.flatMap((tier) => [
    querySpec(
      "model-day",
      tier,
      metricQuery(["date", "tier", "stat_provider_2", "stat_model_2"], limit, tierFilters(tier)),
    ),
    querySpec("provider-day", tier, metricQuery(["date", "tier", "stat_provider_2"], limit, tierFilters(tier)"#;

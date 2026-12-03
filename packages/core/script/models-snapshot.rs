//! Rust counterpart of the TypeScript module `romacode/packages/core/script/models-snapshot.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { gzipSync } from "node:zlib"
//   import type { BunPlugin } from "bun"
//   import { Effect, Schema } from "effect"
//   import { ModelsDev } from "../src/models-dev"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const committedSnapshot_SOURCE: &str = r#"new URL("../src/models-dev/snapshot.txt", import.meta.url)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (async in the original).
pub fn fetchModelsSnapshot() {
    // const source = process.env.ROMACODE_MODELS_URL || "https://models.github.com/reddata997327/romacode"
    //   const url = `${source}${ModelsDev.catalogPath}`
    //   const response = await fetch(url, { signal: AbortSignal.timeout(30_000) })
    //   if (!response.ok) throw new Error(`${url} returned ${response.status} ${response.statusText}`)
    //   return validateModelsSnapshot(trim(await response.text()))
}
// Original TypeScript signature (async in the original, returns Promise<ModelsDev.CompiledSnapshot>).
pub fn compileModelsSnapshot(_text: String) {
    // return (await compile(text)).compiled
}
pub fn compiledModelsSnapshotModule(_compiled: String /* ModelsDev.CompiledSnapshot */) {
    // return `export const bundled = ${JSON.stringify(compiled)}\n`
}
// Original TypeScript signature (async in the original).
pub fn bundledModelsSnapshot() {
    // const file = process.env.ROMACODE_MODELS_SNAPSHOT
    //   const { compiled, providers } = await compile(await Bun.file(file ?? committedSnapshot).text())
    //   if (file) {
    //     if (providers < MINIMUM_PROVIDERS)
    //       throw new Error(`models.dev catalog has ${providers} providers, expected at least ${MINIMUM_PROVIDERS}`)
    //     console.log(`bundling models.dev catalog from ${file} (${providers} providers)`)
    //   }
    //   return compiled
}
// Original TypeScript signature (returns BunPlugin).
pub fn modelsSnapshotPlugin(_compiled: String /* ModelsDev.CompiledSnapshot */) {
    // const contents = compiledModelsSnapshotModule(compiled)
    //   return {
    //     name: "romacode-models-snapshot",
    //     setup(build) {
    //       build.onLoad({ filter: /models-dev[/\\]bundled\.[jt]s$/ }, () => ({ contents, loader: "js" }))
    //     },
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A floor, not equality: guards against an error page or a truncated body
// that still parses as a small object.
const MINIMUM_PROVIDERS = 100


// Model fields romacode never reads. Dropping them keeps the bundled copy small; every
// other field, including ones models.dev adds later, is kept as published.
const UNUSED_MODEL_FIELDS = new Set([
  "description",
  "canonical_id",
  "knowledge",
  "last_updated",
  "deprecation_date",
  "open_weights",
  "metadata",
])

const Catalog = Schema.fromJsonString(
  Schema.Record(
    Schema.String,
    Schema.StructWithRest(
      Schema.Struct({ models: Schema.Record(Schema.String, Schema.Record(Schema.String, Schema.Unknown)) }),
      [Schema.Record(Schema.String, Schema.Unknown)],
    ),
  ),
)

function trim(text: string) {
  const catalog = Schema.decodeUnknownSync(Catalog)(text)
  return JSON.stringify(
    Object.fromEntries(
      Object.entries(catalog).map(([id, provider]) => [
        id,
        {
          ...provider,
          models: Object.fromEntries(
            Object.entries(provider.models).map(([modelID, model]) => [
              modelID,
              Object.fromEntries(Object.entries(model).filter(([key]) => !UNUSED_MODEL_FIELDS.has(key))),
            ]),
          ),
        },
      ]),
    ),
  )
}

async function validateModelsSnapshot(text: string) {
  const providers = (await Effect.runPromise(ModelsDev.decodeSnapshot(text))).length
  if (providers < MINIMUM_PROVIDERS)
    throw new Error(`models.dev catalog has ${providers} providers, expected at least ${MINIMUM_PROVIDERS}`)
  return { text, providers }
}

async function compile(text: string) {
  const [base, withSpeeds] = await Promise.all([
    Effect.runPromise(ModelsDev.decodeSnapshotForCompile(text, false)),
    Effect.runPromise(ModelsDev.decodeSnapshotForCompile(text, true)),
  ])
  const baseByID = new Map(base.snapshots.map((snapshot) => [snapshot.info.id, JSON.stringify(snapshot)]))
  const speedDiff = withSpeeds.snapshots.filter((snapshot) => baseByID.get(snapshot.info.id) !== JSON.stringify(snapshot))
  const compiled: ModelsDev.CompiledSnapshot = {
    base: gzipSync(JSON.stringify(base.snapshots), { level: 9 }).toString("base64"),
    speeds: speedDiff.length > 0 ? gzipSync(JSON.stringify(speedDiff), { level: 9 }).toString("base64") : "",
    dateCosts: {
      base: base.dateCosts,
      speeds: withSpeeds.dateCosts,
    },
  }
  return { compiled, providers: base.snapshots.length }
}"#;

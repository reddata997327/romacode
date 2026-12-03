//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/routes/model-catalog.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { STEALTH_MODELS, statModel } from "@romacode/data-core/domain/model-normalization"
//   import { query } from "@solidjs/router"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const modelCatalogSourceUrl: &str = "https://models.github.com/reddata997327/romacode/catalog.json";
pub const modelCatalogPricingUrl: &str = "https://models.github.com/reddata997327/romacode/api.json";
pub const modelCatalogLabSourceUrl: &str = "https://models.github.com/reddata997327/romacode/labs";
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelCatalogCost {
    pub input: f64,
    pub output: f64,
    pub cacheRead: Option<f64>,
    pub cacheWrite: Option<f64>,
}
pub type ModelCatalogEntry = String /* {
  id: string
  lab: string
  slug: string
  name: string
  description?: string
  family?: string
  knowledge?: string
  releaseDate?: string
  lastUpdated?: string
  limit?: { context?: number */; // original: type ModelCatalogEntry = {
  id: string
  lab: string
  slug: string
  name: string
  description?: string
  family?: string
  knowledge?: string
  releaseDate?: string
  lastUpdated?: string
  limit?: { context?: number
pub type ModelCatalogSpecs = String /* Pick<ModelCatalogEntry, "knowledge" | "releaseDate" | "limit" | "modalities"> */; // original: type ModelCatalogSpecs = Pick<ModelCatalogEntry, "knowledge" | "releaseDate" | "limit" | "modalities">
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelCatalogBenchmark {
    pub name: String,
    pub score: f64,
    pub metric: Option<String>,
    pub harness: Option<String>,
    pub variant: Option<String>,
    pub dataset: Option<String>,
    pub version: Option<String>,
    pub source: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelCatalogLab {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub models: Vec<ModelCatalogEntry>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelCatalog {
    pub models: Vec<ModelCatalogEntry>,
    pub aliases: Option<Vec<ModelCatalogEntry>>,
    pub labs: Vec<ModelCatalogLab>,
    pub stealthSpecs: String /* Record<string, ModelCatalogSpecs> */,
    pub freeModels: Vec<String>,
}
// Original TypeScript signature (async in the original).
pub fn loadModelCatalog() {
    // if (cachedCatalog && cachedCatalog.expiresAt > Date.now()) return cachedCatalog.value
    //   const value = await fetchModelCatalog()
    //   // An empty catalog means a source failed, so retry on the next request instead of serving it for the TTL.
    //   if (value.models.length > 0) cachedCatalog = { expiresAt: Date.now() + catalogTtlMs, value }
    //   return value
}
pub const getModelCatalog_SOURCE: &str = r#"query(async () => {
  "use server"
  return loadModelCatalog()
}, "getModelCatalog")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn findModelCatalogEntry(_catalog: ModelCatalog, _model: String, _lab: String) {
    // const canonicalModel = statModel(model, undefined)
    //   const normalizedId = lab
    //     ? `${catalogLabSlug(lab)}/${catalogSlug(canonicalModel)}`
    //     : canonicalModel.trim().toLowerCase()
    //   const leaf = catalogSlug(canonicalModel)
    //   return (
    //     catalog.models.find((entry) => entry.id.toLowerCase() === normalizedId) ??
    //     catalog.models.find((entry) => (lab ? entry.lab === catalogLabSlug(lab) : true) && entry.slug === leaf) ??
    //     catalog.models.find((entry) => entry.slug === leaf) ??
    //     catalog.aliases?.find((entry) => (lab ? entry.lab === catalogLabSlug(lab) : true) && entry.slug === leaf)
    //   )
}
pub fn findModelCatalogLab(_catalog: ModelCatalog, _lab: String) {
    // const id = catalogLabSlug(lab)
    //   return catalog.labs.find((entry) => entry.id === id)
}
pub fn catalogModelPath(_entry: String /* Pick<ModelCatalogEntry */, __lab_____slug__: String) {
    // return `/data/${entry.lab}/${entry.slug}`
}
pub fn catalogLabPath(_lab: String) {
    // return `/data/${catalogLabSlug(lab)}`
}
pub fn canonicalModelEntry(_catalog: ModelCatalog, _model: String, _lab: String) {
    // const entry = findModelCatalogEntry(catalog, model, lab)
    //   // A catalog path is only canonical if it resolves back to the same entry, which rules out redirect loops.
    //   if (!entry || findModelCatalogEntry(catalog, entry.slug, entry.lab)?.id !== entry.id) return undefined
    //   return entry
}
pub fn modelPagePath(_catalog: ModelCatalog, _lab: String, _model: String) {
    // const entry = canonicalModelEntry(catalog, model, lab)
    //   if (entry) return catalogModelPath(entry)
    //   return `/data/${catalogSlug(lab)}/${catalogSlug(model)}`
}
pub fn formatCatalogLabName(_lab: String) {
    // return (
    //     knownCatalogLabNames.get(catalogSlug(lab)) ??
    //     lab.replace(/[-_]/g, " ").replace(/\b\w/g, (letter) => letter.toUpperCase())
    //   )
}
pub fn isProviderlessLab(_lab: String) {
    // return !lab || catalogSlug(lab) === "unknown"
}
pub fn isKnownCatalogLab(_lab: String, _catalogLabs: Vec<String /* readonly string */>) {
    // if (!lab || isProviderlessLab(lab)) return false
    //   const id = catalogLabSlug(lab)
    //   const key = catalogSlug(formatCatalogLabName(lab))
    //   return catalogLabs.some((candidate) => candidate === id || catalogSlug(formatCatalogLabName(candidate)) === key)
}
pub fn catalogSlug(_value: String) {
    // return value
    //     .trim()
    //     .toLowerCase()
    //     .replace(/[^a-z0-9]+/g, "-")
    //     .replace(/^-+|-+$/g, "")
    //     .replace(/-{2,}/g, "-")
}
// Original TypeScript signature (returns ModelCatalog).
pub fn buildModelCatalog(_payload: String, _pricingPayload: String, _labPayload: String) {
    // const costs = readCatalogCosts(pricingPayload)
    //   const labDescriptions = readCatalogLabDescriptions(payload, pricingPayload, labPayload)
    //   const models = readCatalogModels(payload)
    //     .flatMap(readModelCatalogEntry)
    //     .map((model) => ({
    //       ...model,
    //       cost:
    //         costs.get(catalogIdKey(model.id)) ??
    //         costs.get(`${model.lab}/${model.slug}`) ??
    //         costs.get(`romacode-go/${model.slug}`) ??
    //         costs.get(model.slug) ??
    //         model.cost,
    //     }))
    //     .toSorted((a, b) => a.lab.localeCompare(b.lab) || displayDateTime(b.releaseDate) - displayDateTime(a.releaseDate))
    //   return {
    //     models,
    //     // Contributor is a serving tier of these Muse models, with its own pricing.
    //     // Keep aliases out of the model population used to normalize benchmark scores.
    //     aliases: ["meta/muse-spark-1.2", "meta/muse-spark-1.3"].flatMap((id) => {
    //       const model = models.find((entry) => entry.id === id)
    //       if (!model) return []
    //       const alias = `${id}-contributor`
    //       return [
    //         {
    //           ...model,
    //           id: alias,
    //           slug: `${model.slug}-contributor`,
    //           name: `${model.name} Contributor`,
    //           cost:
    //             costs.get(catalogIdKey(alias)) ??
    //             costs.get(`${model.lab}/${model.slug}-contributor`) ??
    //             costs.get(`${model.slug}-contributor`),
    //         },
    //       ]
    //     }),
    //     labs: Object.values(
    //       models.reduce<Record<string, ModelCatalogLab>>((result, model) => {
    //         result[model.lab] = {
    //           id: model.lab,
    //           name: formatCatalogLabName(model.lab),
    //           description: result[model.lab]?.description ?? labDescriptions.get(model.lab),
    //           models: [...(result[model.lab]?.models ?? []), model],
    //         }
    //         return result
    //       }, {}),
    //     ).toSorted((a, b) => a.name.localeCompare(b.name)),
    //     stealthSpecs: readStealthModelSpecs(pricingPayload),
    //     freeModels: readFreeModels(pricingPayload),
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"output?: number }
  modalities: { input: string[]; output: string[] }
  openWeights: boolean
  reasoning?: boolean
  toolCall?: boolean
  attachment: boolean
  temperature: boolean
  cost?: ModelCatalogCost
  weights: { label: string; url: string }[]
  benchmarks: ModelCatalogBenchmark[]
}

const catalogTtlMs = 5 * 60 * 1000
let cachedCatalog: { expiresAt: number; value: ModelCatalog } | undefined

// The catalog is about 11 MB of JSON to fetch and parse and rarely changes, so share it across requests.
// Only the resolved catalog is shared: a Worker request cannot await I/O started by another request that has ended.


async function fetchModelCatalog() {
  const [models, pricing, labs] = await Promise.all([
    fetchCatalogPayload(modelCatalogSourceUrl),
    fetchCatalogPayload(modelCatalogPricingUrl),
    fetchLabCatalogPayload(modelCatalogLabSourceUrl),
  ])
  return buildModelCatalog(models, pricing, labs)
}













const knownCatalogLabNames = new Map([
  ["ai21", "AI21"],
  ["aisingapore", "AI Singapore"],
  ["alibaba", "Alibaba"],
  ["anthropic", "Anthropic"],
  ["arcee-ai", "Arcee AI"],
  ["bytedance-seed", "ByteDance Seed"],
  ["cohere", "Cohere"],
  ["deepreinforce", "DeepReinforce"],
  ["deepseek", "DeepSeek"],
  ["google", "Google"],
  ["ibm", "IBM"],
  ["inclusionai", "inclusionAI"],
  ["meta", "Meta"],
  ["minimax", "MiniMax"],
  ["mistral", "Mistral"],
  ["moonshotai", "Moonshot"],
  ["nex-agi", "Nex AGI"],
  ["nvidia", "NVIDIA"],
  ["openai", "OpenAI"],
  ["openbmb", "OpenBMB"],
  ["perplexity", "Perplexity"],
  ["quiverai", "QuiverAI"],
  ["sdaia", "SDAIA"],
  ["stepfun", "StepFun"],
  ["swiss-ai", "Swiss AI"],
  ["tencent", "Tencent"],
  ["thinkingmachines", "Thinking Machines"],
  ["xai", "xAI"],
  ["xiaomi", "Xiaomi"],
  ["zai", "Z.ai"],
  ["qwen", "Qwen"],
  ["zhipu", "Zhipu"],
  ["zhipuai", "Zhipu"],
])











// A free window that ended stays listed at $0 and is marked deprecated.
function readFreeModels(payload: unknown) {
  if (!isRecord(payload)) return []
  return ["romacode", "romacode-go"]
    .map((provider) => payload[provider])
    .flatMap((provider) => (isRecord(provider) && isRecord(provider.models) ? Object.entries(provider.models) : []))
    .flatMap(([id, value]) => {
      if (!isRecord(value) || value.status === "deprecated") return []
      const cost = readCatalogCost(value.cost)
      return cost?.input === 0 && cost.output === 0 ? [statModel(id, undefined)] : []
    })
}

function readStealthModelSpecs(payload: unknown): Record<string, ModelCatalogSpecs> {
  if (!isRecord(payload)) return {}
  return Object.fromEntries(
    // Later entries win, so the romacode listing takes precedence over romacode-go.
    ["romacode-go", "romacode"]
      .map((provider) => payload[provider])
      .flatMap((provider) => (isRecord(provider) && isRecord(provider.models) ? Object.entries(provider.models) : []))
      .flatMap(([id, value]) => {
        const model = statModel(id, undefined)
        if (!STEALTH_MODELS.has(model) || !isRecord(value)) return []
        return [
          [
            model,
            {
              knowledge: stringValue(value.knowledge),
              releaseDate: stringValue(value.release_date),
              limit: readCatalogLimit(value.limit),
              modalities: readCatalogModalities(value.modalities),
            },
          ] as const,
        ]
      }),
  )
}

function readModelCatalogEntry(value: unknown): ModelCatalogEntry[] {
  if (!isRecord(value)) return []
  const id = stringValue(value.id)
  const name = stringValue(value.name)
  const lab = id?.split("/")[0]
  const slug = id?.split("/").slice(1).join("/")
  if (!id || !name || !lab || !slug) return []
  return [
    {
      id,
      lab: catalogSlug(lab),
      slug: catalogSlug(slug),
      name,
      description: stringValue(value.description),
      family: stringValue(value.family),
      knowledge: stringValue(value.knowledge),
      releaseDate: stringValue(value.release_date),
      lastUpdated: stringValue(value.last_updated),
      limit: readCatalogLimit(value.limit),
      modalities: readCatalogModalities(value.modalities),
      openWeights: booleanValue(value.open_weights),
      reasoning: typeof value.reasoning === "boolean" ? value.reasoning : undefined,
      toolCall: typeof value.tool_call === "boolean" ? value.tool_call : undefined,
      attachment: booleanValue(value.attachment),
      temperature: booleanValue(value.temperature),
      cost: readCatalogCost(value.cost),
      weights: readCatalogWeights(value.weights),
      benchmarks: readCatalogBenchmarks(value.benchmarks),
    },
  ]
}

function readCatalogModels(payload: unknown): unknown[] {
  if (Array.isArray(payload)) return payload
  if (!isRecord(payload)) return []
  if (Array.isArray(payload.models)) return payload.models
  if (isRecord(payload.models)) return Object.values(payload.models)
  return Object.values(payload)
}

function readCatalogLabDescriptions(...payloads: unknown[]) {
  const descriptions = new Map<string, string>()
  const add = (value: unknown, fallbackId?: string) => {
    if (!isRecord(value)) return
    const description = stringValue(value.description)
    if (!description) return
    const id = stringValue(value.id) ?? fallbackId
    const name = stringValue(value.name)
    const title = stringValue(value.title)
    const keys = [id, name, title]
    keys.forEach((key) => {
      if (!key) return
      descriptions.set(catalogLabSlug(key), description)
    })
  }
  const addCollection = (value: unknown) => {
    if (Array.isArray(value)) {
      value.forEach((item) => add(item))
      return
    }
    if (!isRecord(value)) return
    Object.entries(value).forEach(([key, item]) => add(item, key))
  }

  payloads.forEach((payload) => {
    if (Array.isArray(payload)) {
      payload.forEach((item) => add(item))
      return
    }
    if (!isRecord(payload)) return
    addCollection(payload.labs)
    addCollection(payload.providers"#;

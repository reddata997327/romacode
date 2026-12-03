//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/lib/comparison-pages.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { catalogSlug, findModelCatalogEntry, type ModelCatalog, type ModelCatalogEntry } from "../routes/model-catalog"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ResolvedComparisonFamily = String /* ComparisonFamilyDefinition & {
  model: ModelCatalogEntry
} */; // original: type ResolvedComparisonFamily = ComparisonFamilyDefinition & {
  model: ModelCatalogEntry
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ComparisonFamiliesItem {
    pub slug: String,
    pub name: String,
    pub lab: String,
    pub prefixes: String,
    pub aliases: String,
    pub preferredFamilies: String,
}

pub fn comparisonFamilies() -> Vec<ComparisonFamiliesItem> {
    vec![
        ComparisonFamiliesItem { slug: "gpt", name: "GPT", lab: "openai", prefixes: "[\"gpt\", \"o\"]", aliases: "[\"openai\"]", preferredFamilies: "[\"gpt\", \"o\"]" },
        ComparisonFamiliesItem { slug: "claude", name: "Claude", lab: "anthropic", prefixes: "[\"claude\"]", aliases: "[\"anthropic\"]", preferredFamilies: "[\"claude-sonnet\", \"claude-opus\"]" },
        ComparisonFamiliesItem { slug: "gemini", name: "Gemini", lab: "google", prefixes: "[\"gemini\"]", aliases: "[\"google\"]", preferredFamilies: "[\"gemini-pro\", \"gemini-flash\", \"gemini\"]" },
        ComparisonFamiliesItem { slug: "deepseek", name: "DeepSeek", lab: "deepseek", prefixes: "[\"deepseek\"]", aliases: "", preferredFamilies: "[\"deepseek-thinking\", \"deepseek\"]" },
        ComparisonFamiliesItem { slug: "qwen", name: "Qwen", lab: "alibaba", prefixes: "[\"qwen\"]", aliases: "[\"alibaba\"]", preferredFamilies: "[\"qwen\"]" },
        ComparisonFamiliesItem { slug: "glm", name: "GLM", lab: "zhipuai", prefixes: "[\"glm\"]", aliases: "[\"zhipu\", \"zhipuai\", \"zai\"]", preferredFamilies: "[\"glm\"]" },
        ComparisonFamiliesItem { slug: "kimi", name: "Kimi", lab: "moonshotai", prefixes: "[\"kimi\"]", aliases: "[\"moonshot\", \"moonshotai\"]", preferredFamilies: "[\"kimi-k2\", \"kimi-thinking\"]" },
        ComparisonFamiliesItem { slug: "minimax", name: "MiniMax", lab: "minimax", prefixes: "[\"minimax\"]", aliases: "", preferredFamilies: "" },
        ComparisonFamiliesItem { slug: "grok", name: "Grok", lab: "xai", prefixes: "[\"grok\"]", aliases: "[\"xai\"]", preferredFamilies: "[\"grok\"]" },
        ComparisonFamiliesItem { slug: "mistral", name: "Mistral", lab: "mistral", prefixes: "[\"mistral\", \"magistral\", \"devstral\", \"codestral\"]", aliases: "", preferredFamilies: "[\"mistral-large\", \"mistral-medium\", \"mistral-small\"]" },
        ComparisonFamiliesItem { slug: "llama", name: "Llama", lab: "meta", prefixes: "[\"llama\"]", aliases: "[\"meta\"]", preferredFamilies: "" },
        ComparisonFamiliesItem { slug: "nemotron", name: "Nemotron", lab: "nvidia", prefixes: "[\"nemotron\", \"llama-nemotron\"]", aliases: "[\"nvidia\"]", preferredFamilies: "" },
        ComparisonFamiliesItem { slug: "mimo", name: "MiMo", lab: "xiaomi", prefixes: "[\"mimo\"]", aliases: "[\"xiaomi\"]", preferredFamilies: "" },
        ComparisonFamiliesItem { slug: "command", name: "Command", lab: "cohere", prefixes: "[\"command\"]", aliases: "[\"cohere\"]", preferredFamilies: "[\"command-a\", \"command-r\"]" },
        ComparisonFamiliesItem { slug: "sonar", name: "Sonar", lab: "perplexity", prefixes: "[\"sonar\"]", aliases: "[\"perplexity\"]", preferredFamilies: "[\"sonar-pro\", \"sonar-reasoning\", \"sonar\"]" },
        ComparisonFamiliesItem { slug: "longcat", name: "LongCat", lab: "meituan", prefixes: "[\"longcat\"]", aliases: "[\"meituan\"]", preferredFamilies: "" },
        ComparisonFamiliesItem { slug: "step", name: "Step", lab: "stepfun", prefixes: "[\"step\"]", aliases: "[\"stepfun\"]", preferredFamilies: "" },
        ComparisonFamiliesItem { slug: "mai", name: "MAI", lab: "microsoft", prefixes: "[\"mai\"]", aliases: "[\"microsoft\"]", preferredFamilies: "" },
    ]
}
pub fn resolveComparisonFamily(_catalog: ModelCatalog, _value: String) {
    // const family = findComparisonFamily(value)
    //   if (!family) return undefined
    //   const model = comparisonFamilyCandidates(catalog, family.slug)[0]
    //   if (!model) return undefined
    //   return { ...family, model } satisfies ResolvedComparisonFamily
}
pub fn findComparisonFamily(_value: String) {
    // const slug = catalogSlug(value)
    //   return comparisonFamilies.find((family) => family.slug === slug || family.aliases?.includes(slug))
}
pub fn comparisonFamilyCandidates(_catalog: ModelCatalog, _value: String) {
    // const family = findComparisonFamily(value)
    //   if (!family) return []
    //   const matches = catalog.models
    //     .filter((model) => model.lab === family.lab && isFamilyModel(model, family) && isGeneralComparisonModel(model))
    //     .toSorted((a, b) => comparisonFamilyModelSort(a, b, family))
    //   return matches.filter((model) => !isDuplicateAliasModel(model, matches))
}
pub fn comparisonSitemapModels(_catalog: ModelCatalog, _leaderboard: Vec<String /* { model: string; provider: string }[] = */>) {
    // return uniqueModels([
    //     ...comparisonFamilies.flatMap((family) => comparisonFamilyCandidates(catalog, family.slug).slice(0, 2)),
    //     ...leaderboard.flatMap((entry) => {
    //       const model =
    //         findModelCatalogEntry(catalog, entry.model, entry.provider) ?? findModelCatalogEntry(catalog, entry.model)
    //       return model && isGeneralComparisonModel(model) ? [model] : []
    //     }),
    //   ]).toSorted((a, b) => a.id.localeCompare(b.id))
}
pub fn canonicalModelComparisonPath(_first: ModelCatalogEntry, _second: ModelCatalogEntry) {
    // const models = [first, second].toSorted((a, b) => a.id.localeCompare(b.id))
    //   return `/data/compare/${models[0].lab}/${models[0].slug}/${models[1].lab}/${models[1].slug}`
}
pub fn canonicalFamilyComparisonPath(_first: ResolvedComparisonFamily, _second: ResolvedComparisonFamily) {
    // const families = [first, second].toSorted((a, b) => a.slug.localeCompare(b.slug))
    //   return `/data/compare/${families[0].slug}/${families[1].slug}`
}
pub fn latestFamilyComparisonPath(_catalog: ModelCatalog, _first: ModelCatalogEntry, _second: ModelCatalogEntry) {
    // const firstFamily = comparisonFamilyForModel(catalog, first)
    //   const secondFamily = comparisonFamilyForModel(catalog, second)
    //   if (!firstFamily || !secondFamily || firstFamily.slug === secondFamily.slug) return undefined
    //   if (firstFamily.model.id !== first.id || secondFamily.model.id !== second.id) return undefined
    //   return canonicalFamilyComparisonPath(firstFamily, secondFamily)
}
pub fn comparisonFamilyForModel(_catalog: ModelCatalog, _model: ModelCatalogEntry) {
    // const family = comparisonFamilies.find(
    //     (candidate) => candidate.lab === model.lab && isFamilyModel(model, candidate) && isGeneralComparisonModel(model),
    //   )
    //   if (!family) return undefined
    //   const latest = comparisonFamilyCandidates(catalog, family.slug)[0]
    //   if (!latest) return undefined
    //   return { ...family, model: latest } satisfies ResolvedComparisonFamily
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type ComparisonFamilyDefinition = {
  slug: string
  name: string
  lab: string
  prefixes: string[]
  aliases?: string[]
  preferredFamilies?: string[]
}

















function isFamilyModel(model: ModelCatalogEntry, family: ComparisonFamilyDefinition) {
  const values = [model.family, model.slug, model.name]
    .filter((value): value is string => Boolean(value))
    .map(catalogSlug)
  return family.prefixes.some((prefix) => values.some((value) => value === prefix || value.startsWith(`${prefix}-`)))
}

function isGeneralComparisonModel(model: ModelCatalogEntry) {
  const input = model.modalities.input.map(catalogSlug)
  const output = model.modalities.output.map(catalogSlug)
  if (!input.includes("text") || !output.includes("text")) return false
  return !/(?:^|-)(?:audio|embedding|guard|image|moderation|omni|rerank|safety|speech|transcribe|tts|vision)(?:-|$)/.test(
    model.slug,
  )
}

function comparisonFamilyModelSort(
  first: ModelCatalogEntry,
  second: ModelCatalogEntry,
  family: ComparisonFamilyDefinition,
) {
  return (
    displayDateTime(second.releaseDate ?? second.lastUpdated) -
      displayDateTime(first.releaseDate ?? first.lastUpdated) ||
    preferredFamilyIndex(first, family) - preferredFamilyIndex(second, family) ||
    modelVariantPenalty(first) - modelVariantPenalty(second) ||
    first.slug.length - second.slug.length ||
    first.name.localeCompare(second.name)
  )
}

function preferredFamilyIndex(model: ModelCatalogEntry, family: ComparisonFamilyDefinition) {
  const index = family.preferredFamilies?.indexOf(catalogSlug(model.family ?? "")) ?? -1
  return index === -1 ? (family.preferredFamilies?.length ?? 0) : index
}

function modelVariantPenalty(model: ModelCatalogEntry) {
  return /(?:highspeed|latest|preview|turbo|ultraspeed)/.test(model.slug) ? 1 : 0
}

function isDuplicateAliasModel(model: ModelCatalogEntry, models: ModelCatalogEntry[]) {
  if (!/(?:-latest|-highspeed|-ultraspeed)$/.test(model.slug)) return false
  return models.some(
    (candidate) =>
      candidate.id !== model.id &&
      candidate.releaseDate === model.releaseDate &&
      candidate.family === model.family &&
      !/(?:-latest|-highspeed|-ultraspeed)$/.test(candidate.slug),
  )
}

function uniqueModels(models: ModelCatalogEntry[]) {
  return models.reduce<{ ids: Set<string>; models: ModelCatalogEntry[] }>(
    (result, model) => {
      if (result.ids.has(model.id)) return result
      result.ids.add(model.id)
      result.models.push(model)
      return result
    },
    { ids: new Set(), models: [] },
  ).models
}

function displayDateTime(value: string | undefined) {
  if (!value) return 0
  const date = new Date(value)
  if (!Number.isNaN(date.getTime())) return date.getTime()
  const year = Number(value.match(/\d{4}/)?.[0] ?? 0)
  return Number.isFinite(year) ? year : 0
}"#;

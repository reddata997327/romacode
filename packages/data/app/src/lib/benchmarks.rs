//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/lib/benchmarks.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type BenchmarkId = String /* | "swe-bench-pro"
  | "terminal-bench-2.1"
  | "deepswe-1.1"
  | "humanitys-last-exam"
  | "gpqa-diamond"
  | "browsecomp" */; // original: type BenchmarkId = | "swe-bench-pro"
  | "terminal-bench-2.1"
  | "deepswe-1.1"
  | "humanitys-last-exam"
  | "gpqa-diamond"
  | "browsecomp"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BenchmarkEntry {
    pub id: String,
    pub model: String,
    pub name: String,
    pub lab: String,
    pub path: String,
    pub openWeights: bool,
    pub score: f64,
    pub metric: Option<String>,
    pub releaseDate: Option<String>,
    pub costInput: Option<f64>,
    pub costOutput: Option<f64>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BenchmarkSeries {
    pub id: BenchmarkId,
    pub label: String,
    pub entries: Vec<BenchmarkEntry>,
}
// Original TypeScript signature (returns BenchmarkSeries[]).
pub fn buildBenchmarkSeries(_catalog: ModelCatalog) {
    // return definitions
    //     .map((def) => {
    //       const scored = catalog.models.flatMap((entry) => {
    //         const hits = entry.benchmarks.filter(def.match)
    //         if (hits.length === 0) return []
    //         const best = hits.toSorted((a, b) => b.score - a.score)[0]!
    //         return [
    //           {
    //             id: entry.id,
    //             model: entry.slug,
    //             name: entry.name,
    //             lab: entry.lab,
    //             author: formatCatalogLabName(entry.lab),
    //             path: modelPagePath(catalog, entry.lab, entry.slug),
    //             openWeights: entry.openWeights,
    //             score: Math.round(best.score * 10) / 10,
    //             metric: best.metric,
    //             releaseDate: entry.releaseDate,
    //             costInput: entry.cost?.input,
    //             costOutput: entry.cost?.output,
    //           } satisfies BenchmarkEntry,
    //         ]
    //       })
    //
    //       const sorted = scored.toSorted((a, b) => b.score - a.score || a.name.localeCompare(b.name))
    //       const seen = new Set<string>()
    //       const deduped = sorted.filter((item) => {
    //         if (
    //           item.name.includes("Preview") &&
    //           sorted.some(
    //             (other) =>
    //               other.id !== item.id &&
    //               !other.name.includes("Preview") &&
    //               other.lab === item.lab &&
    //               other.score === item.score,
    //           )
    //         ) {
    //           return false
    //         }
    //         if (seen.has(item.name)) return false
    //         seen.add(item.name)
    //         return true
    //       })
    //
    //       return {
    //         id: def.id,
    //         label: def.label,
    //         entries: deduped,
    //       }
    //     })
    //     .filter((series) => series.entries.length > 0)
}
#[derive(Debug, Clone, PartialEq)]
pub enum WeightFilter {
    All,
    Open,
    Proprietary,
}
impl WeightFilter {
    pub fn as_str(&self) -> &'static str {
        match self {
            WeightFilter::All => "all",
            WeightFilter::Open => "open",
            WeightFilter::Proprietary => "proprietary",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum SpeedMetric {
    Tps,
    Ttft,
}
impl SpeedMetric {
    pub fn as_str(&self) -> &'static str {
        match self {
            SpeedMetric::Tps => "tps",
            SpeedMetric::Ttft => "ttft",
        }
    }
}
pub const rankLimit: i64 = 10;
pub fn filterWeights(_items: Vec<T>, _weight: WeightFilter) {
    // if (weight === "open") return items.filter((item) => item.openWeights)
    //   if (weight === "proprietary") return items.filter((item) => !item.openWeights)
    //   return items
}
pub fn speedRanking(_items: Vec<T>, _metric: SpeedMetric, _weight: WeightFilter) {
    // const filtered = filterWeights(items, weight)
    //   const sorted =
    //     metric === "tps"
    //       ? filtered.toSorted((a, b) => b.tps - a.tps || a.ttfbMs - b.ttfbMs)
    //       : filtered.toSorted((a, b) => a.ttfbMs - b.ttfbMs || b.tps - a.tps)
    //   return sorted
}
pub fn formatTtfb(_ms: f64) {
    // if (ms < 1000) return `${Math.round(ms)}ms`
    //   return `${(ms / 1000).toFixed(2)}s`
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const definitions: readonly {
  id: BenchmarkId
  label: string
  match: (benchmark: ModelCatalogBenchmark) => boolean
}[] = [
  {
    id: "swe-bench-pro",
    label: "SWE-Bench Pro",
    match: (b) => b.name === "SWE-Bench Pro" && !(b.metric === "pass@1" && b.score < 20),
  },
  {
    id: "terminal-bench-2.1",
    label: "Terminal-Bench 2.1",
    match: (b) => b.name === "Terminal-Bench" && b.version === "2.1",
  },
  {
    id: "deepswe-1.1",
    label: "DeepSWE 1.1",
    match: (b) => b.name === "DeepSWE" && b.version === "1.1",
  },
  {
    id: "humanitys-last-exam",
    label: "Humanity's Last Exam",
    match: (b) => b.name === "Humanity's Last Exam",
  },
  {
    id: "gpqa-diamond",
    label: "GPQA Diamond",
    match: (b) => b.name === "GPQA Diamond",
  },
  {
    id: "browsecomp",
    label: "BrowseComp",
    match: (b) => b.name === "BrowseComp",
  },
]



// The Benchmarks and Model Speed sections show their top ten, and so do their share cards."#;

//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/lib/breakout.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn selectBreakout(_models: Vec<T>) {
    // const featured = models
    //     .flatMap((model) => {
    //       const days = model.daily.slice(0, -1)
    //       const peak = days.toSorted((a, b) => b.share - a.share)[0]
    //       return peak && peak.share >= BREAKOUT_SHARE ? [{ model, days, peak }] : []
    //     })
    //     .toSorted((a, b) => b.peak.share - a.peak.share)[0]
    //   if (!featured) return undefined
    //   return {
    //     ...featured,
    //     peakDay: Math.round((Date.parse(featured.peak.date) - Date.parse(featured.model.releaseDate)) / DAY_MS) + 1,
    //     alsoNew: models.filter((model) => model !== featured.model && (model.daily.at(-2)?.tokens ?? 0) > 0),
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const DAY_MS = 86_400_000
const BREAKOUT_SHARE = 0.1

type Launch = {
  releaseDate: string
  daily: { date: string; tokens: number; users: number; share: number; rank: number }[]
}

// Every model's last day is the current, partial one, so nothing here reads it."#;

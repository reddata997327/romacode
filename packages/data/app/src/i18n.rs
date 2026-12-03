//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/i18n.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { tag, type Locale } from "./lib/language"
//   import { dict as ar } from "./i18n/ar"
//   import { dict as br } from "./i18n/br"
//   import { dict as da } from "./i18n/da"
//   import { dict as de } from "./i18n/de"
//   import { dict as es } from "./i18n/es"
//   import { dict as fr } from "./i18n/fr"
//   import { dict as it } from "./i18n/it"
//   import { dict as ja } from "./i18n/ja"
//   import { dict as ko } from "./i18n/ko"
//   import { dict as no } from "./i18n/no"
//   import { dict as pl } from "./i18n/pl"
//   import { dict as ru } from "./i18n/ru"
//   import { dict as th } from "./i18n/th"
//   import { dict as tr } from "./i18n/tr"
//   import { dict as uk } from "./i18n/uk"
//   import { dict as zh } from "./i18n/zh"
//   import { dict as zht } from "./i18n/zht"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Key = String /* keyof typeof en */; // original: type Key = keyof typeof en
pub type Dict = String /* Record<Key, string> */; // original: type Dict = Record<Key, string>
pub fn dict(_locale: Locale) {
    // return dictionaries[locale]
}
pub fn translate(_locale: Locale, _key: Key, _params: String /* Record<string */, _string___number_: String) {
    // const text = dictionaries[locale][key]
    //   if (!params) return text
    //   return (
    //     text
    //       // A word that agrees with a count, in the forms the locale's plural rules ask for, other being the fallback:
    //       // {{count|one:day|other:days}}.
    //       .replace(/\{\{(\w+)\|([^}]*)\}\}/g, (raw, key: string, forms: string) => {
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const en = {
  "app.title": "AI Model Usage Rankings | Romacode Data",
  "app.description":
    "Explore Romacode usage across AI models, including token volume, rankings, market share, token pricing, session cost, cache ratio, and geo breakdowns.",
  "app.unfurlAlt": "Romacode Data wordmark on a dark patterned background",
  "nav.dataHome": "Data Home",
  "nav.topModels": "Top Models",
  "nav.leaderboard": "Leaderboard",
  "nav.uniqueUsers": "Unique Users",
  "nav.sessionCost": "Session Cost",
  "nav.tokenCost": "Token Cost",
  "nav.cacheRatio": "Cache Ratio",
  "nav.marketShare": "Market Share",
  "nav.geoBreakdown": "Geo Breakdown",
  "nav.benchmarks": "Benchmarks",
  "nav.modelSpeed": "Model Speed",
  "nav.speed": "Speed",
  "nav.overview": "Overview",
  "nav.usage": "Usage",
  "nav.users": "Users",
  "nav.efficiency": "Efficiency",
  "nav.peers": "Peers",
  "nav.models": "Models",
  "header.brandLabel": "Data home",
  "header.sectionNavLabel": "Data sections",
  "header.githubAria": "Star Romacode on GitHub",
  "header.github": "GitHub",
  "header.tryRomacode": "Try Romacode",
  // The header button's label on phones: the same where it fits beside the 20px product name at 375px, else a short
  // "Try now".
  "header.tryRomacodeShort": "Try Romacode",
  "header.openNav": "Open navigation",
  "header.closeNav": "Close navigation",
  "theme.groupLabel": "Theme",
  "theme.dark": "Dark",
  "theme.light": "Light",
  "theme.system": "System",
  "footer.modelData": "Model Data",
  "footer.legal": "Legal",
  "footer.connect": "Connect",
  "footer.language": "Language",
  "footer.terms": "Terms of service",
  "footer.privacy": "Privacy policy",
  "footer.contact": "Contact us",
  "footer.community": "Community",
  "footer.youtube": "YouTube",
  "footer.homeAria": "Romacode Home",
  "footer.status.operational": "All systems operational",
  "footer.status.degraded": "Degraded performance",
  "footer.status.outage": "Service disruption",
  "footer.status.unknown": "System status",
  "footer.copyright": "© 2026 Anomaly Innovations Inc.",
  "bridge.learnMore": "LEARN MORE",
  "product.allUsers": "All Users",
  "product.zen": "Models",
  "product.go": "Go",
  "range.1D": "1 Day",
  "range.1W": "1 Week",
  "range.2W": "2 Weeks",
  "range.1M": "1 Month",
  "range.2M": "2 Months",
  "chart.weekly": "7 Days",
  "chart.daily": "Yesterday",
  "chart.period.daily": "Daily",
  "chart.period.weekly": "Weekly",
  "chart.input": "Input",
  "chart.output": "Output",
  "chart.cached": "Cached",
  "chart.uncached": "Uncached",
  "chart.ratio": "Ratio",
  "chart.model": "Model",
  "chart.cacheRatio": "Cache Ratio",
  "chart.costSession": "Cost/Session",
  "chart.tokensSession": "Tokens/Session",
  "chart.costPerSession": "COST / SESSION",
  "chart.tokensPerSession": "TOKENS / SESSION",
  "chart.live": "Live",
  "chart.percent": "percent",
  "chart.leaderboardAria": "Model token leaderboard",
  "chart.scrollableLeaderboardAria": "Scrollable model token leaderboard",
  "chart.byAuthor": "by {{author}}",
  "chart.vsPreviousWeek": "vs previous week",
  "chart.date": "Date",
  "home.updated": "Updated",
  "home.noRows": "No rows yet",
  "home.justNow": "just now",
  "home.heroCopy": "See which models are winning real usage, how the mix is shifting, and what that means for cost.",
  "home.summary":
    "As of {{date}}, {{first}} led Romacode usage over the past 7 days with {{firstTokens}} tokens, followed by {{second}} ({{secondTokens}}) and {{third}} ({{thirdTokens}}).",
  "home.loadingTitle": "Loading data",
  "home.loadingDescription": "Reading model aggregates.",
  "home.usageTitle": "Usage",
  "home.topModelsDescription": "Usage of models across Romacode.",
  "home.noUsageTitle": "No usage data",
  "home.noUsageDescription": "No model rows matched this product and range.",
  "home.noLeaderboardTitle": "No leaderboard data",
  "home.noLeaderboardDescription": "No model rows matched this product and range.",
  "home.productFilter": "Product filter",
  "home.dateRange": "Date range",
  "home.stackedUsageChart": "Stacked top model usage chart",
  "home.total": "total",
  "home.modelUsers": "model users",
  "home.new": "New",
  "home.uniqueUsersTitle": "Unique Users",
  "home.uniqueUsersDescription": "Romacode users by model.",
  "home.noUserDataTitle": "No user data",
  "home.noUserDataDescription": "No user-bearing model rows matched this window.",
  "home.uniqueUsersChart": "Stacked unique user chart by model",
  "home.marketShareTitle": "Market Share",
  "home.marketShareDescription": "Compare token share by model author.",
  "home.noMarketTitle": "No market data",
  "home.noMarketDescription": "No model rows matched this range.",
  "home.marketChart": "Market share by model author",
  "home.noData": "No data",
  "home.showAll": "Show all {{count}}",
  "home.showTop": "Show top {{count}}",
  "home.geoTitle": "Geographic Breakdown",
  "home.noGeoTitle": "No geo data",
  "home.noGeoDescription": "No geo rows matched this range.",
  "home.unknown": "Unknown",
  "home.tokenCostTitle": "Token Cost",
  "home.tokenCostDescription": "Price per 1M tokens.",
  "home.noTokenCostTitle": "No token cost data",
  "home.noTokenCostDescription": "No cost-bearing model rows matched this product.",
  "home.cacheRatioTitle": "Cache Ratio",
  "home.cacheRatioDescription": "Share of input tokens served from cache.",
  "home.noCacheTitle": "No cache ratio data",
  "home.noCacheDescription": "No input-token model rows matched this product.",
  "home.sessionCostTitle": "Session Cost",
  "home.sessionCostDescription": "Average cost per session.",
  "home.noSessionCostTitle": "No session cost data",
  "home.noSessionCostDescription": "No session-bearing model rows matched this product.",
  "home.costSession": "Cost/Session",
  "home.newModelsTitle": "New Models",
  "home.newModelsDescription": "The biggest launch of the past 30 days.",
  "home.retentionDescription": "Weekly users returning the next week.",
  "home.noRetentionTitle": "No ret"#;

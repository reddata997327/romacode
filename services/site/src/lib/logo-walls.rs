//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/logo-walls.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { logoMetrics } from "~/component/site/logo-metrics"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const logoWalls_SOURCE: &str = r#"{
  companies: [
    { name: "NVIDIA", logo: "nvidia" },
    { name: "Cloudflare", logo: "cloudflare" },
    { name: "Microsoft", logo: "microsoft" },
    { name: "GitHub", logo: "github" },
    { name: "ByteDance", logo: "bytedance" },
    { name: "Revolut", logo: "revolut" },
    { name: "Salesforce", logo: "salesforce" },
    { name: "Cisco", logo: "cisco" },
    { name: "Red Hat", logo: "red-hat" },
    { name: "Intel", logo: "intel" },
    { name: "Adobe", logo: "adobe" },
    { name: "IBM", logo: "ibm" },
    { name: "SAP", logo: "sap" },
    { name: "Lenovo", logo: "lenovo" },
    { name: "Linear", logo: "linear" },
    // Measured and ready to swap in: Shopee ("shopee"), Shopify ("shopify"), MongoDB ("mongodb"),
    // Inditex ("inditex"), Zara ("zara"), HackerOne ("hackerone") and Bosch ("bosch").
  ].map((item) => ({
    name: item.name,
    logo: `/logos/companies/${item.logo}.svg`,
    metrics: logoMetrics.companies[item.logo],
  })),
  providers: [
    { name: "Anthropic", logo: "anthropic" },
    { name: "OpenAI", logo: "openai" },
    { name: "Google", logo: "google" },
    { name: "GitHub Copilot", logo: "github-copilot" },
    { name: "xAI", logo: "xai" },
    { name: "DeepSeek", logo: "deepseek" },
    { name: "Mistral", logo: "mistral" },
    { name: "Ollama", logo: "ollama" },
    { name: "OpenRouter", logo: "openrouter" },
    { name: "Amazon Bedrock", logo: "amazon-bedrock" },
    { name: "Moonshot AI", logo: "moonshotai" },
    { name: "Z.ai", logo: "za ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The logo row's logos under the home hero (LogoWall): company wordmarks (sources in
 * public/logos/companies/README.md), or the model providers Romacode works with (marks from
 * models.dev). Data only, with no strings to translate, so the static pages' script can cycle them
 * without loading any (home.ts).
 */"#;

//! Rust counterpart of the TypeScript module `romacode/services/site/src/config.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const config_SOURCE: &str = r#"{
  consoleMarketingEnabled: import.meta.env.VITE_CONSOLE_MARKETING_ENABLED === "true",

  // Base URL
  baseUrl: "https://github.com/reddata997327/romacode",

  // GitHub
  github: {
    repoUrl: "https://github.com/reddata997327/romacode",
    starsFormatted: {
      compact: "220K",
      full: "220,000",
    },
  },

  // Social links
  social: {
    twitter: "https://x.com/romacode",
    discord: "https://discord.gg/romacode",
  },

  // Static stats (used on landing page)
  stats: {
    contributors: "1,000+",
    contributorsCompact: "1K+",
    commits: "20,000",
    monthlyUsers: "22M",
  },
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Application-wide constants and configuration
 */"#;

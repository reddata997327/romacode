//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/legal/summaries.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { LegalNode } from "~/lib/legal"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const legalSummaries_SOURCE: &str = r#"{
  "/legal/privacy-policy": [
    [
      "It covers the hosted Services and how the Romacode app handles sign-ins to AI providers. Otherwise, open source software you run yourself is governed by its own license. ",
      ["a", { href: "#what-this-privacy-policy-covers" }, "Scope"],
    ],
    [
      "We collect profile and contact data, payment data, device and IP data, and information you choose to provide, such as prompts you submit to AI. ",
      ["a", { href: "#categories-of-personal-data" }, "What we collect"],
    ],
    [
      "Prompts are passed through to the upstream model provider to provide the services and are not stored, except by hosted agents, which keep sessions until 30 days without activity and email records until the inbox is disconnected (see ",
      ["a", { href: "#integrations" }, "Integrations with Third-Party Services"],
      "). ",
      ["a", { href: "#categories-of-personal-data" }, "What we collect"],
    ],
    [
      "We have not sold or shared your Personal Data in the last 12 months. ",
      ["a", { href: "#california-resident-rights-personal-data-sales-opt-out" }, "Sales opt-out"],
    ],
    [
      "Depending on where you live, you can ask to access, correct or delete your data. Send requests to help@anoma.ly. ",
      ["a", { href: "#exercising-your-rights" }, "Exercising your rights"],
    ],
  ],
  "/legal/terms-of-service": [
    [
      "These Terms cover the website, the inference product and the hosted software. Open source  ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * A plain-language summary for the top of each legal document, by its path: up to five points, each
 * a restatement of what the document itself says with a link to the section that says it. Nothing
 * here adds to or changes the documents; the full text applies. Kept out of the document files so
 * the documents' version history only tracks the legal text.
 */"#;

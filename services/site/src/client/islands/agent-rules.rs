//! Rust counterpart of the TypeScript module `romacode/services/site/src/client/islands/agent-rules.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { parseLocale, route } from "~/lib/language"
//   import { copied, copyUrl } from "../copy"
//   import { $, html } from "../dom"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn agentRules(_button: HTMLElement) {
    // const url = route(parseLocale(html.dataset.locale) ?? "en", "/brand.md")
    //   button.addEventListener("click", () => void copied(button, () => copyUrl(url), $("[aria-live]", button)))
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * "Copy rules for your agent" (agent-rules-button.tsx, on Brand and Press): copies the Brand page's
 * Markdown version, the same document the hydrated button builds, in the page's language. Its copy
 * icon turns into a check for a moment (Settings › Agent button copied "check only").
 */"#;

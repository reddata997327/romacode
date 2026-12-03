//! Rust counterpart of the TypeScript module `romacode/services/site/src/client/strings.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Key } from "~/i18n"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const clientStrings: Vec<&str> = vec!["site.theme.cycle", "site.theme.system", "site.theme.light", "site.theme.dark", "nav.openMenu", "site.closeMenu", "site.view.person", "site.view.markdown", "site.status.prefix", "site.status.operational", "site.footer.status", "site.status.operationalHeadline", "site.status.degradedHeadline", "site.status.outageHeadline", "site.status.unknownHeadline", "changelog.share.copied", "site.action.copied", "site.action.copiedCommand", "site.action.copiedThisCommand", "site.action.copy", "site.download.thisComputer", "site.hexPromo.label", "footer.wordmark.option", "footer.wordmark.moved", "footer.wordmark.picked", "footer.wordmark.dropped", "footer.wordmark.cancelled"];

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The strings the script shows, in the page's language: the server writes them on the site root
 * (`data-strings`, component/site/site.tsx), so the script loads no translations.
 */"#;

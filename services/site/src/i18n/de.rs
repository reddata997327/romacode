//! Rust counterpart of the TypeScript module `romacode/services/site/src/i18n/de.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Dict } from "./en"
//   import { dict as en } from "./en"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const dict_SOURCE: &str = r#"{
  ...en,
  "nav.github": "GitHub",
  "nav.docs": "Doku",
  "nav.changelog": "Changelog",
  "nav.discord": "Discord",
  "nav.x": "X",
  "nav.enterprise": "Enterprise",
  "nav.zen": "Romacode Models",
  "nav.login": "Anmelden",
  "nav.free": "Download",
  "nav.home": "Start",
  "nav.openMenu": "Menü öffnen",
  "nav.getStartedFree": "Kostenlos starten",
  "nav.logoAlt": "Romacode",
  "nav.logoHome": "Romacode-Startseite",
  "nav.context.copyLogo": "Logo als SVG kopieren",
  "nav.context.copyWordmark": "Wortmarke als SVG kopieren",
  "nav.context.brandAssets": "Marken-Assets",
  "footer.github": "GitHub",
  "footer.docs": "Doku",
  "footer.changelog": "Changelog",
  "footer.discord": "Discord",
  "footer.x": "X",
  "legal.brand": "Marke",
  "legal.privacy": "Datenschutz",
  "legal.terms": "AGB",
  "legal.englishOnly": "Dieses Dokument ist nur auf Englisch verfügbar.",
  "notFound.title": "Nicht gefunden | Romacode",
  "notFound.heading": "404 – Seite nicht gefunden",
  "notFound.docs": "Dokumentation",
  "notFound.github": "GitHub",
  "notFound.discord": "Discord",
  "notFound.logoLightAlt": "Helles Romacode-Logo",
  "notFound.logoDarkAlt": "Dunkles Romacode-Logo",
  "common.cancel": "Abbrechen",
  "common.creating": "Wird erstellt…",
  "common.create": "Erstellen",
  "common.videoUnsupported": "Dein Browser unterstützt das Video-Tag nicht.",
  "common.figure": "Abb. {{n}}.",
  "common.faq": "FAQ",
  "common.learnMore": "Mehr erfahren",
  "app.meta.description": "Romacode – der ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

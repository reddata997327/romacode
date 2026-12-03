//! Rust counterpart of the TypeScript module `romacode/services/site/src/i18n/bs.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Dict } from "./en"
//   import { dict as en } from "./en"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const dict_SOURCE: &str = r#"{
  ...en,
  "nav.github": "GitHub",
  "nav.docs": "Dokumentacija",
  "nav.data": "Podaci",
  "nav.enterprise": "Za preduzeća",
  "nav.free": "Preuzmi",
  "nav.language": "Jezik",
  "nav.logoHome": "Romacode početna",
  "footer.changelog": "Dnevnik promjena",
  "footer.discord": "Discord",
  "footer.x": "X",
  "footer.wordmark.name": "Romacode",
  "footer.wordmark.letters": "Slova Romacode logotipa",
  "footer.wordmark.roleLetter": "pomično slovo",
  "footer.wordmark.instructions":
    "Povucite slovo da ga pomjerite. Na tastaturi pritisnite razmaknicu da podignete slovo, strelice da ga pomjerite i razmaknicu da ga spustite, ili Alt i strelicu da ga odmah pomjerite.",
  "footer.wordmark.option": "{{letter}}, pozicija {{position}} od {{count}}",
  "legal.brand": "Brend",
  "legal.privacy": "Privatnost",
  "legal.terms": "Uslovi",
  "common.cancel": "Otkaži",
  "changelog.share.copied": "Link je kopiran",
  "site.newTabSuffix": " (otvara se u novoj kartici)",
  "site.code.copy": "Kopiraj kod",
  "site.code.failed": "Greška",
  "site.code.copied": "Kopirano u međuspremnik",
  "site.code.failedHint": "Kopiranje nije uspjelo. Označite kod ručno.",
  "site.action.copy": "Kopiraj",
  "site.action.copied": "Kopirano",
  "site.nav.product": "Proizvod",
  "site.contents": "Sadržaj",
  "docs.section.overview": "Pregled",
  "docs.section.build": "Izrada",
  "docs.lockup.sectionDocs": "{{section}} dokumentacija",
  "docs.lockup.switchLabel": "{{name}}, promijeni dokumentaciju",
  "docs.lo ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Bosnian, for the V1 docs' Bosnian pages (src/docs/document.tsx). The site has no Bosnian, so this has
// only the strings a docs page shows; the rest stays English."#;

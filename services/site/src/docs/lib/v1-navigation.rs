//! Rust counterpart of the TypeScript module `romacode/services/site/src/docs/lib/v1-navigation.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { latestDocs, v1Docs } from "../config"
//   import type { Locale } from "~/lib/language"
//   import { docsHref, type DocsSection } from "./navigation"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct V1LocalesItem {
    pub path: String,
    pub label: String,
}

pub fn v1Locales() -> Vec<V1LocalesItem> {
    vec![
        V1LocalesItem { path: "", label: "English" },
        V1LocalesItem { path: "ar", label: "العربية" },
        V1LocalesItem { path: "bs", label: "Bosanski" },
        V1LocalesItem { path: "da", label: "Dansk" },
        V1LocalesItem { path: "de", label: "Deutsch" },
        V1LocalesItem { path: "es", label: "Español" },
        V1LocalesItem { path: "fr", label: "Français" },
        V1LocalesItem { path: "it", label: "Italiano" },
        V1LocalesItem { path: "ja", label: "日本語" },
        V1LocalesItem { path: "ko", label: "한국어" },
        V1LocalesItem { path: "nb", label: "Norsk Bokmål" },
        V1LocalesItem { path: "pl", label: "Polski" },
        V1LocalesItem { path: "pt-br", label: "Português (Brasil)" },
        V1LocalesItem { path: "ru", label: "Русский" },
        V1LocalesItem { path: "th", label: "ไทย" },
        V1LocalesItem { path: "tr", label: "Türkçe" },
        V1LocalesItem { path: "zh-cn", label: "简体中文" },
        V1LocalesItem { path: "zh-tw", label: "繁體中文" },
    ]
}
pub type V1Locale = String /* { path: string */; // original: type V1Locale = { path: string
pub fn v1Page(_slug: String) {
    // const [first, ...rest] = slug.split("/")
    //   const locale = v1Locales.find((locale) => locale.path && locale.path === first)
    //   if (!locale) return { locale: v1Locales[0], page: slug }
    //   return { locale, page: rest.join("/") || "index" }
}
pub fn v1Slug(_locale: V1Locale, _page: String) {
    // if (!locale.path) return page
    //   return page === "index" ? locale.path : `${locale.path}/${page}`
}
// Original TypeScript signature (returns DocsSection).
pub fn v1Section(_locale: V1Locale, _titles: String /* Map<string */, _string_: String) {
    // return {
    //     key: "docs",
    //     title: "Docs",
    //     landingSlug: v1Slug(locale, "index"),
    //     groups: groups.map((pages, index) => ({
    //       title: index ? groupTitles[locale.path][index - 1] : undefined,
    //       items: pages.flatMap((page) => {
    //         const title = named[page]?.title ?? titles.get(page)
    //         if (!title) return []
    //         return [{ title, slug: v1Slug(locale, page), href: named[page]?.href }]
    //       }),
    //     })),
    //   }
}
pub fn latestHref(_page: String, _latestSlugs: Vec<String /* readonly string */>) {
    // const slug = renamed[page] ?? page
    //   return latestSlugs.includes(slug) ? docsHref(slug, latestDocs) : latestDocs.base
}
pub fn v1Href(_slug: String, _v1Slugs: Vec<String /* readonly string */>) {
    // const page = Object.keys(renamed).find((page) => renamed[page] === slug) ?? slug
    //   return v1Slugs.includes(page) ? docsHref(page, v1Docs) : v1Docs.base
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The V1 docs' languages, as their Starlight app had them: the folder
 * and the name, with `<html lang>` and the site's strings (src/i18n) where they aren't the folder's
 * name. The site has no Bosnian; src/i18n/bs.ts has the strings a docs page shows.
 */
 label: string; lang?: string; site?: Locale }

// The sidebar's group titles in each language (Usage, Configure, Develop), from the Starlight config.
const groupTitles: Record<string, readonly string[]> = {
  "": ["Usage", "Configure", "Develop"],
  ar: ["الاستخدام", "الإعداد", "التطوير"],
  bs: ["Korištenje", "Podešavanje", "Razvoj"],
  da: ["Brug", "Konfiguration", "Udvikling"],
  de: ["Nutzung", "Konfiguration", "Entwicklung"],
  es: ["Uso", "Configuración", "Desarrollo"],
  fr: ["Utilisation", "Configuration", "Développement"],
  it: ["Utilizzo", "Configurazione", "Sviluppo"],
  ja: ["使い方", "設定", "開発"],
  ko: ["사용", "구성", "개발"],
  nb: ["Bruk", "Konfigurasjon", "Utvikling"],
  pl: ["Użycie", "Konfiguracja", "Rozwój"],
  "pt-br": ["Uso", "Configuração", "Desenvolvimento"],
  ru: ["Использование", "Настройка", "Разработка"],
  th: ["การใช้งาน", "การกำหนดค่า", "การพัฒนา"],
  tr: ["Kullanım", "Yapılandırma", "Geliştirme"],
  "zh-cn": ["使用", "配置", "开发"],
  "zh-tw": ["使用", "設定", "開發"],
}

/** A V1 page's language, from its slug's first segment (`ja/config`), and its slug in English (`config`). */


/** A V1 page in a language: `ja/config`, or `config` in English. */


// The sidebar's pages in order, by their English slug. Go and the Console were V1 pages that are
// Console pages in the latest docs.
const groups = [
  "index config providers network enterprise troubleshooting windows-wsl",
  "go tui cli web ide console github gitlab",
  "tools rules agents models themes keybinds commands formatters permissions policies lsp mcp-servers acp skills references custom-tools",
  "sdk server plugins ecosystem",
].map((pages) => pages.split(" "))
const named: Record<string, { title: string; href?: string }> = {
  "windows-wsl": { title: "Windows" },
  go: { title: "Go", href: docsHref("console/go", latestDocs) },
  console: { title: "Console", href: docsHref("console", latestDocs) },
}

/**
 * The V1 docs' one section in a language: its pages named by their titles there (`titles`, by English
 * slug), as Starlight named them.
 */


// V1 pages at another address in the latest docs.
const renamed: Record<string, string> = {
  acp: "cli/acp",
  keybinds: "cli/keybinds",
  tui: "cli/tui",
  web: "cli/web",
  sdk: "build/sdk",
  rules: "instructions",
}

/**
 * The latest docs' version of a V1 page (its English slug), or their intro when they have none: a
 * missing /docs page goes back to V1 (route.ts), so linking it would loop.
 */


/** The V1 version of a latest docs page, or the V1 intro when it has none. */"#;

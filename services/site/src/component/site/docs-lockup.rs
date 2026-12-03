//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/docs-lockup.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import "./docs-lockup.css"
//   import { For } from "solid-js"
//   import { useI18n } from "~/context/i18n"
//   import type { I18n } from "~/context/i18n-context"
//   import { docsProducts } from "~/lib/docs-content"
//   import { docsUrl, v1DocsUrl } from "~/lib/docs"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DocsVersionsItem {
    pub id: String,
    pub label: String,
    pub meta: String,
}

pub fn docsVersions() -> Vec<DocsVersionsItem> {
    vec![
        DocsVersionsItem { id: "latest", label: "V2", meta: "(latest)" },
        DocsVersionsItem { id: "v1", label: "V1", meta: "" },
    ]
}
pub type DocsVersion = String /* (typeof docsVersions)[number]["id"] */; // original: type DocsVersion = (typeof docsVersions)[number]["id"]
pub fn docsSectionName(_i18n: I18n, _section: String) {
    // if (section === "Docs") return i18n.t("nav.docs")
    //   if (section === "Build") return i18n.t("docs.section.build")
    //   if (section === "Console") return i18n.t("docs.nav.console")
    //   return section
}
pub fn DocsLockup(_props: String /* { inline?: "sidebar" | "topbar"; home?: string } */) {
    // const i18n = useI18n()
    //   const label = () => docsSectionName(i18n, "Docs")
    //
    //   return (
    //     <div data-component="docs-lockup" data-host={props.inline}>
    //       <a data-slot="word" href={props.home ?? docsUrl()} aria-label={i18n.t("docs.lockup.home", { name: label() })}>
    //         {label()}
    //       </a>
    //     </div>
    //   )
}
// (translation of export `DocsSectionLinks` fell back to source preservation: 'V')
pub const DOCSSECTIONLINKS_ORIGINAL: &str = r#"export function DocsSectionLinks(props: {
  /** The current section's key (`docs`, `cli`, `build`, `api`, `console`), not its translated name. */
  current: string
  v1?: boolean
  v1Href?: string
  /** The sections' links in the page's language (the latest docs have prefixed languages). */
  hrefs?: Record<string, string>
}) {
  const i18n = useI18n()
  const sections = () => docsProducts.filter((product) => product.label !== "V"#;

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** A docs section's name in the page's language: "Docs", "Build" and "Console" translate, the other product names don't. */


/**
 * The docs lockup word beside the Romacode mark ("DOCS"): a plain link to the docs home with no
 * dropdown, matching the Data and Console headers. Rendered server-side in both the sidebar and
 * the phone top bar so docs pages never hydrate. `home` is the home in the page's language.
 */


/**
 * The flat docs section sub-links in the header (Overview, CLI, Build, API, Console, plus V1):
 * aligned with the article column on desktop, and a sticky horizontal strip under the top bar on
 * phones and tablets.
 */
1")
  const linkLabel = (label: string) =>
    label === "Docs" ? i18n.t("docs.section.overview") : docsSectionName(i18n, label)

  return (
    <nav data-component="docs-sections" aria-label={i18n.t("docs.navigation")}>
      <div data-slot="inner">
        <ul data-slot="links">
          <For each={sections()}>
            {(product) => (
              <li>
                <a
                  href={props.hrefs?.[product.label] ?? product.href}
                  aria-current={!props.v1 && props.current === product.label.toLowerCase() ? "page" : undefined}
                >
                  {linkLabel(product.label)}
                </a>
              </li>
            )}
          </For>
        </ul>
        <span data-slot="divider" aria-hidden="true" />
        <a
          data-slot="v1"
          href={props.v1Href ?? v1DocsUrl()}
          aria-label={i18n.t("docs.version.v1Docs")}
          aria-current={props.v1 ? "page" : undefined}
        >
          V1
        </a>
      </div>
    </nav>
  )
}"#;

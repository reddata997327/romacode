//! Rust counterpart of the TypeScript module `romacode/services/site/src/routes/press/index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Rich } from "~/component/site/rich-text"
//   import { rich } from "~/i18n/rich"
//   import { Marked } from "~/component/site/marked"
//   import "~/component/site/doc-list.css"
//   import "./index.css"
//   import { Title, Meta } from "@solidjs/meta"
//   import { Dynamic } from "solid-js/web"
//   import { createMemo, createSignal, For, Match, onCleanup, onMount, Show, Switch, type JSX } from "solid-js"
//   import { LocaleLinks } from "~/component/locale-links"
//   import { ShareMeta } from "~/component/share-meta"
//   import { ogImage } from "~/lib/og"
//   import { breadcrumbData, JsonLd } from "~/component/structured-data"
//   import { Site, SettingsSelect, type SettingsSectionID } from "~/component/site/site"
//   import {
//   import { useMarkdown, useMarkdownSource } from "~/component/site/use-markdown"
//   import { Faq } from "~/component/faq"
//   import { ContentsMenu, OnThisPage, SectionHeading, slug } from "~/component/site/on-this-page"
//   import { AgentRulesButton } from "~/component/site/agent-rules-button"
//   import { useI18n } from "~/context/i18n"
//   import { pageData } from "~/lib/page-data"
//   import { useLanguage } from "~/context/language"
//   import { englishText, localize } from "~/i18n/content"
//   import { pressSource } from "~/i18n/content/areas/press"
//   import { changelog } from "~/lib/changelog"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn Press() {
    // const i18n = useI18n()
    //   const language = useLanguage()
    //   const content = createMemo(() => localize(language.locale(), "press", pressContent(i18n.t, language.route)))
    //   // Heading ids stay English in every locale, so links to /press#contact keep working.
    //   const english = createMemo(() => englishText(content(), pressSource))
    //   const anchor = (text: string) => slug(english().get(text) ?? text)
    //   const data = pageData(() => changelog())
    //   const releases = createMemo(() => pressReleases(data() ?? [], language.route, language.tag(language.locale())))
    //   const markdown = useMarkdown("/press", pressMarkdown, { releases: () => data() ?? [] })
    //   const [copied, setCopied] = createSignal<string>()
    //   // The boilerplate accordion: Romacode open from the server render. Rows animate only once someone
    //   // has toggled one, so the first paint never runs the opening animation. The static page drives the
    //   // same markup from src/client/islands/press.ts.
    //   const [openProducts, setOpenProducts] = createSignal(["Romacode"])
    //   const [accordionReady, setAccordionReady] = createSignal(false)
    //   onMount(() => {
    //     // A link to a closed row (#boilerplate-…, or anything inside one) opens it.
    //     const reveal = () => {
    //       const target = location.hash ? document.getElementById(decodeURIComponent(location.hash.slice(1))) : null
    //       const row = target?.closest<HTMLElement>('[data-slot="boilerplate-accordion"] > li')
    //       const name = row?.querySelector('[data-slot="faq-question-text"]')?.textContent
    //       if (!row || !name) return
    //       setOpenProducts((list) => (list.includes(name) ? list : [...list, name]))
    //       requestAnimationFrame(() => target?.scrollIntoView())
    //     }
    //     reveal()
    //     window.addEventListener("hashchange", reveal)
    //     onCleanup(() => window.removeEventListener("hashchange", reveal))
    //   })
    //   // "Copy rules for your agent" copies the Brand page's own Markdown, so the two never drift.
    //   const brandRules = useMarkdownSource("/brand", brandMarkdown)
    //   const rulesLabel = createMemo(() => localize(language.locale(), "brand", brandContent(i18n.t)).hero.copy)
    //
    //   // The sections in page order, for "Contents". Hidden sections leave the list too.
    //   const sections = createMemo(() =>
    //     [
    //       content().about.title,
    //       content().facts.title,
    //       siteSettings.pressMilestones === "on" ? content().milestones.title : undefined,
    //       content().product.title,
    //       siteSettings.pressNews === "on" ? content().news.title : undefined,
    //       siteSettings.pressMedia === "on" ? content().media.title : undefined,
    //       content().brand.title,
    //       content().people.items.length > 0 ? content().people.title : undefined,
    //       content().company.title,
    //       content().anomalyLogo.title,
    //       content().coverage.items.length > 0 ? content().coverage.title : undefined,
    //       content().contact.title,
    //     ]
    //       .filter((title) => title !== undefined)
    //       .map((title) => ({ id: anchor(title), title })),
    //   )
    //
    //   /** Copies text and marks `key` as copied for a moment. * /
    //   const copy = (key: string, value: string) => {
    //     void navigator.clipboard.writeText(value)
    //     setCopied(key)
    //     setTimeout(() => setCopied((current) => (current === key ? undefined : current)), 1500)
    //   }
    //
    // // ... (truncated 244 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The product list styles (product-list.css). This page used to get them only once the product
// page's code had loaded in the background; pages now load other pages' code on intent.

// One-line Anomaly projects for Settings › Press Anomaly projects "list".
const projectLines: Record<string, string> = {
  Romacode: "The open source coding agent.",
  SST: "Build full-stack apps on your own infrastructure.",
  OpenTUI: "A library to build terminal user interfaces.",
  "Models.dev": "An open source database of AI models.",
  Hex: "Local voice dictation for Mac, Windows and Linux.",
  OpenTunnel: "Encrypted public URLs for apps on your machine.",
}


                      <a
                        href={release.href}
                        data-slot="version"
                        aria-label={`${release.tag}, ${release.features[0]}`}
                        lang="en"
                      >
                        {release.tag}
                      </a>
                    </div>
                    {/* Release titles come from the English release notes. */}
                    <div data-slot="entry" lang="en">
                      <strong>{release.features[0]}</strong>
                      <Show when={release.features.length > 1}>
                        <span>{release.features.slice(1).join(" · ")}</span>
                      </Show>
                    </div>
                  </li>
                )}
              </For>
            </ol>
          </Show>
          <p data-slot="text">
            <a href={content().news.changelog.href}>{content().news.changelog.text}</a>
            {" · "}
            <a href={content().news.feed.href}>{content().news.feed.text}</a>
          </p>
        </Section>
      </Show>

      <Show when={siteSettings.pressMedia === "on"}>
        <Section title={content().media.title} design="pressMedia pressMediaLayout">
          <div data-slot="paragraphs">
            <p data-slot="text">{content().media.intro}</p>
            <p data-slot="text">{content().media.note}</p>
          </div>
          <MediaGallery products={content().media.products} style={siteSettings.pressMediaLayout} />
        </Section>
      </Show>

      <Section title={content().brand.title}>
        <div data-slot="paragraphs">
          <p data-slot="text">
            {content().brand.before}
            <a href={content().brand.link.href}>{content().brand.link.text}</a>
            {content().brand.after}
          </p>
          <p data-slot="text">{content().brand.usage}</p>
        </div>
        <div data-slot="links">
          <a href={content().brand.all.href} download="romacode-brand-assets.zip" data-component="site-button">
            {content().brand.all.text}
            <DownloadIcon />
          </a>
          <AgentRulesButton label={rulesLabel().text} copied={rulesLabel().copied} source={brandRules} />
        </div>
      </Section>

      <Show when={content().people.items.length > 0}>
        <Section title={content().people.title}>
          <ul data-component="press-people">
            <For each={content().people.items}>
              {(person) => (
                <li>
                  <Show when={person.photo}>{(photo) => <img src={photo()} alt={person.name} loading="lazy" />}</Show>
                  <Show when={person.href} fallback={<strong>{person.name}</strong>}>
                    {(href) => <a href={href()}>{person.name}</a>}
                  </Show>
                  <span data-slot="role">{person.role}</span>
                  <span>{person.bio}</span>
                </li>
              )}
            </For>
          </ul>
          <Show when={content().people.photosZip}>
            {(zip) => (
              <div data-slot="links">
                <a
                  href={zip()}
                  download="romacode-press-photos.zip"
                  data-component="site-button"
                  data-variant="neutral"
                >
                  Download photos and bios
                  <DownloadIcon />
                </a>
              </div>
            )}
          </Show>
        </Section>
      </Show>

      <Section title={content().company.title} design="pressCompany">
        <div data-slot="paragraphs">
          <p data-slot="text">{content().company.lead}</p>
          <p data-slot="text">
            <Rich value={rich(content().company.more, content().company.links)} />
          </p>
        </div>
        {/* The legal index's list (doc-list.css): the same rows, type, spacing and hover. */}
        <ul
          data-component="legal-list"
          data-style="rows"
          data-hover={siteSettings.legalRowHover}
          data-slot="projects"
          data-design="pressCompany legalRowHover"
        >
          <For each={content().company.projects}>
            {(project) => {
              // Romacode is this site; the other projects open in a new tab.
              const external = !project.href.startsWith("https://github.com/reddata997327/romacode")
              return (
                <li>
                  <a
                    href={project.href}
                    target={external ? "_blank" : undefined}
                    rel={external ? "noopener" : undefined}
                    aria-label={external ? i18n.t("site.newTab", { label: project.name }) : project.name}
                    aria-describedby={`project-${slug(project.name)}`}
                  >
                    <span data-slot="title">
                      {project.name}
                      {/* The nav's new-tab arrow, 6px after the name. */}
                      <Show when={external}>
                        <ExternalArrow />
                      </Show>
                    </span>
                    <span data-slot="description" id={`project-${slug(project.name)}`}>
                      {siteSettings.pressCompany === "list" ? projectLines[project.name] : project.body}
                    </span>
                  </a>
         "#;

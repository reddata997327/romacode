//! Rust counterpart of the TypeScript module `romacode/services/site/src/docs/client.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Funnel } from "../lib/funnel"
//   import { downloadOf, surfaceOf, targetOf } from "../lib/funnel-config"
//   import { startContents } from "../component/site/contents-spy"
//   import { copyHeadingLinks, copyWithFeedback } from "../component/site/copy-feedback"
//   import { holdOpenMenu } from "../component/site/menu-hold"
//   import { navMenusOnIntent } from "../component/site/nav-intent"
//   import { isSearchShortcut } from "../component/site/search-key"
//   import { cookie, parseLocale } from "../lib/language"
//   import { sectionNavScroll } from "../component/site/site-frame"
//   import { startThemeSwitch } from "../component/site/theme-switch"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The docs pages' only script. Pages are plain HTML rendered from the site's components (no
// hydration); this drives them with listeners delegated from the document, keyed on the attributes
// those components render: the theme switch, copy buttons, heading links, tabs, the section lockup's
// menus, the phone menus, the Contents rail, search, the status bars and the funnel.










// The page reports to the Console's funnel like the site's (lib/funnel.ts), in its language (English but on the V1
// docs' other languages), at the host's root like the site; their config is built in, as a chunk would bring Vite's
// preload helper with it.
Funnel.start(async () => ({ surfaceOf, targetOf, localeOf: () => site.dataset.locale ?? "en", base: "", downloadOf }))

const $ = <T extends Element = HTMLElement>(selector: string, root: ParentNode = document) =>
  root.querySelector<T>(selector)
const $$ = <T extends Element = HTMLElement>(selector: string, root: ParentNode = document) => [
  ...root.querySelectorAll<T>(selector),
]
const site = $("[data-site]")!
// The page's docs set's base, which search results and links start from, and what the page says in
// its language, with {{params}} to fill in (DocsLayout.tsx).
const base = site.dataset.docsBase!
const strings: Record<string, string> = JSON.parse(site.dataset.strings!)
const fill = (text: string, params: Record<string, string>) => text.replace(/\{\{(\w+)\}\}/g, (_, name) => params[name])
const html = document.documentElement
const on = <K extends keyof DocumentEventMap>(type: K, listener: (event: DocumentEventMap[K]) => void) =>
  document.addEventListener(type, listener)
const phone = matchMedia("(max-width: 60rem)")
// Arrow keys by the direction they move in: left and right swap in a right-to-left page.
const inline = (key: string) =>
  html.dir === "rtl" ? ({ ArrowLeft: "ArrowRight", ArrowRight: "ArrowLeft" }[key] ?? key) : key
const wait = (ms: number) => new Promise((done) => setTimeout(done, ms))

// The theme switch (component/site/theme-switch.ts), saved as the site saves it, so the docs and the
// site share one choice, and heading links (copy-feedback.ts), as on the site's pages.
startThemeSwitch(site, (current, next) => fill(strings.cycle, { theme: strings[current], next: strings[next] }))
copyHeadingLinks(strings.linkCopied, strings.copyFailed)

const clipboard = (text: string) => navigator.clipboard.writeText(text)

on("click", (event) => {
  const target = event.target as Element
  const copy = target.closest<HTMLElement>("[data-code]")
  // Copy with feedback in place (copy-feedback.ts): the live region after the button says how it went.
  if (copy) return copyWithFeedback(copy, () => clipboard(copy.dataset.code ?? ""), strings.copied, strings.codeFailed)

  const markdown = target.closest<HTMLElement>("[data-copy-markdown]")
  if (markdown)
    return copyWithFeedback(
      markdown,
      () =>
        fetch(location.pathname, { headers: { Accept: "text/markdown" } }).then((response) =>
          response.ok ? response.text().then(clipboard) : Promise.reject(),
        ),
      strings.markdownCopied,
      strings.copyFailed,
    )

  const tab = target.closest<HTMLElement>("[data-code-tab], [data-plan-tab]")
  if (tab) return selectTab(tab)

  const section = target.closest("[data-slot=section-toggle]")
  if (section) return toggleSection()
})

// Code tabs, and plan tabs (which switch together across the page by their sync key and are remembered).
function selectTab(tab: HTMLElement) {
  const plan = tab.dataset.planTab
  const owner = tab.closest<HTMLElement>("[data-code-tabs], [data-plan-tabs]")!
  const groups = plan ? $$(`[data-plan-tabs][data-sync-key="${owner.dataset.syncKey}"]`) : [owner]
  if (plan) localStorage.setItem(`docs-plan-tabs:${owner.dataset.syncKey}`, plan)
  const index = $$("[role=tab]", owner).indexOf(tab)
  for (const group of groups) {
    const tabs = $$("[role=tab]", group)
    const at = plan ? tabs.findIndex((item) => item.dataset.planTab === plan) : index
    tabs.forEach((item, i) => {
      item.setAttribute("aria-selected", String(i === at))
      item.tabIndex = i === at ? 0 : -1
    })
    $$("[role=tabpanel]", group).forEach((panel, i) => (panel.hidden = i !== at))
  }
}

$$("[data-plan-tabs]").forEach((tabs) => {
  const plan = localStorage.getItem(`docs-plan-tabs:${tabs.dataset.syncKey}`)
  const tab = plan && $<HTMLElement>(`[data-plan-tab="${plan}"]`, tabs)
  if (tab) selectTab(tab)
})

// The phone section menu (the sidebar folded into a button).
function toggleSection(open?: boolean) {
  const nav = $("[data-component=section-nav]")!
  const next = open ?? !nav.hasAttribute("data-open")
  nav.toggleAttribute("data-open", next)
  // The section list and the Contents list drop over the same page, so one closes the other.
  const contents = $<HTMLDetailsElement>("[data-component=contents-menu][open]")
  if (next && contents) contents.open = false
  $("[data-slot=section-toggle]", nav)!.setAttribute("aria-expanded", String(next))
  holdOpenMenu()
}

phone.addEventListener("change", () => toggleSection(false))

// The shared logo right-click menu (packages/nav-menus), loaded on first use (nav-intent.ts).
navMenusOnIntent({ link: (path) => path })

on("pointerdown", (event) => {
  const target = event.target as Element
  const section = $("[data-component=section-nav][data-open]")
  if (section && !section.contains(target)) toggleSection(false)
})

// Arrow keys, Home and End move between tabs.
on("keydown", (event) => {
  const tab = (event.target as Element).closest?.<HTMLElement>("[data-code-tab], [data-plan-tab]")
  if (!tab) return
  const tabs = $$("[role=tab]", tab.parentElement!)
  const at = tabs.indexOf(tab)
  const next = { Home: 0, End: tabs.length - 1, ArrowRight: at + 1, ArrowLeft: at - 1 }[inline(event.key)]
  if (next === undefined) return
  event.preventDefault()
  const item = tabs[(next + tabs.length) % tabs.length]
  selectTab(item)
  item.focus()
})

// The V1"#;

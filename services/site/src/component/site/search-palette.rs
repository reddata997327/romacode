//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/search-palette.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import "./search-palette.css"
//   import { useLocation } from "@solidjs/router"
//   import { createEffect, createMemo, createSignal, For, on, onCleanup, onMount, Show } from "solid-js"
//   import { useI18n } from "~/context/i18n"
//   import { useLanguage } from "~/context/language"
//   import type { FunnelEvent } from "~/lib/funnel"
//   import { strip } from "~/lib/language"
//   import { devicePreviewOpenEvent, inDevicePreview } from "~/lib/platform"
//   import { siteSettings, type SiteSettings } from "./settings"
//   import { onCloseMenus } from "./menu-open"
//   import { isSearchShortcut } from "./search-key"
//   import { handOff, reveal, trim } from "./search-reveal"
//   import { searchOpenEvent, setSearchAnnouncement, setSearchShown, type SearchVia, type SiteSearchProps } from "./search"
//   import type { SearchAction, SearchGroup, SearchItem, SearchResult } from "./search-index"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn SearchPalette(_props: String /* SiteSearchProps & { openOnMount?: SearchVia } */) {
    // const i18n = useI18n()
    //   const language = useLanguage()
    //   const location = useLocation()
    //   const [open, setOpen] = createSignal(false)
    //   const [closing, setClosing] = createSignal(false)
    //   const [query, setQuery] = createSignal("")
    //   const [active, setActive] = createSignal(0)
    //   const [search, setSearch] = createSignal<SearchModule>()
    //   const [items, setItems] = createSignal<SearchItem[]>([])
    //   const [changelog, setChangelog] = createSignal<SearchItem[]>([])
    //   const [recent, setRecent] = createSignal<{ items: string[]; queries: string[] }>({ items: [], queries: [] })
    //   let input: HTMLInputElement | undefined
    //   let panel: HTMLDivElement | undefined
    //   let list: HTMLDivElement | undefined
    //   let opener: HTMLElement | undefined
    //   let closeTimer: ReturnType<typeof setTimeout> | undefined
    //   // Whether a result was chosen since the search opened, so closing it then isn't a dismissal.
    //   let chosen = false
    //
    //   // Spotlight and minimal are one list; the others follow Settings › Search results.
    //   const grouped = () =>
    //     siteSettings.searchResults === "grouped" &&
    //     siteSettings.searchStyle !== "spotlight" &&
    //     siteSettings.searchStyle !== "minimal"
    //
    //   const rows = createMemo<Row[]>(() => {
    //     const module = search()
    //     if (!module) return []
    //     // The page inside the device preview can't open a preview of its own.
    //     const all = [...items(), ...changelog()].filter((item) => item.action !== "device-preview" || !inDevicePreview())
    //     const text = query().trim()
    //     if (!text) {
    //       const byID = new Map(all.map((item) => [item.id, item]))
    //       const pages = recent()
    //         .items.map((id) => byID.get(id))
    //         .filter((item) => item !== undefined)
    //       const queries = recent().queries.map(
    //         (value): Row => ({
    //           result: {
    //             item: { id: `query:${value}`, group: "Recent", title: value, context: i18n.t("site.search.label") },
    //             score: 0,
    //             title: [],
    //           },
    //           group: "Recent",
    //           query: value,
    //         }),
    //       )
    //       const suggestions = all.filter((item) => item.group === "Pages" || item.group === "Actions")
    //       return [
    //         ...queries,
    //         ...pages.map((item): Row => ({ result: { item, score: 0, title: [] }, group: "Recent" })),
    //         ...suggestions.map((item): Row => ({ result: { item, score: 0, title: [] }, group: item.group })),
    //       ]
    //     }
    //     const results = module.rank(all, text).slice(0, 60)
    //     if (!grouped()) return results.slice(0, 30).map((result) => ({ result, group: result.item.group }))
    //     // Groups in the order of their best result, at most eight rows each.
    //     const order = [...new Set(results.map((result) => result.item.group))]
    //     return order.flatMap((group) =>
    //       results
    // // ... (truncated 4 lines)
}
pub fn searchLook(_s: SiteSettings) {
    // const alpha = s.searchPanelOpacity / 100
    //   const blur = alpha < 1 && s.searchPanelBlur > 0 ? `blur(${s.searchPanelBlur}px)` : ""
    //   // Light: map the page's 0–1 onto lo–1 with contrast(c) then brightness(b), in sRGB like compositing.
    //   const lo = (0.97 - alpha) / (1 - alpha)
    //   const c = (1 - lo) / (1 + lo)
    //   const light = alpha < 0.97 ? `contrast(${c.toFixed(4)}) brightness(${(2 / (1 + c)).toFixed(4)})` : ""
    //   // Dark: scale the page's 0–1 down to 0–hi; the dark panel is 10% white.
    //   const hi = alpha < 1 ? (0.12 - 0.1 * alpha) / (1 - alpha) : 1
    //   const dark = hi < 1 ? `brightness(${hi.toFixed(4)})` : ""
    //   const backdrop = [
    //     s.searchBlur > 0 ? `blur(${s.searchBlur}px)` : "",
    //     s.searchSaturate !== 100 ? `saturate(${s.searchSaturate}%)` : "",
    //     s.searchBrightness !== 100 ? `brightness(${s.searchBrightness}%)` : "",
    //   ].join(" ")
    //   return {
    //     "--search-dim-light": `${s.searchDimLight}%`,
    //     "--search-dim-dark": `${s.searchDimDark}%`,
    //     "--search-backdrop-filter": backdrop.trim() || "none",
    //     "--search-panel-alpha": `${s.searchPanelOpacity}%`,
    //     "--search-panel-filter-light": `${blur} ${light}`.trim() || "none",
    //     "--search-panel-filter-dark": `${blur} ${dark}`.trim() || "none",
    //     "--search-shadow": String(s.searchShadow / 100),
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The ⌘K dialog, loaded by the search shell (search.tsx) on the first ⌘K, Ctrl+K or "/", or once ⌘
 * or Ctrl is pressed. The index loads with a second dynamic import on first open.
 */

type SearchModule = typeof import("./search-index")
type Row = { result: SearchResult; group: SearchGroup; query?: string }

const recentKey = "romacode-site-search-recent"
const listID = "site-search-listbox"
const optionID = (index: number) => `site-search-option-${index}`
const groupID = (index: number) => `site-search-group-${index}`

// Results that stay English in every locale: release notes, the legal documents, the docs (served by
// the docs app) and the Design mode actions.
function englishOnly(item: { id: string; group: string; href?: string; action?: string }) {
  return (
    item.group === "Changelog" ||
    item.group === "Docs" ||
    item.id.startsWith("legal:") ||
    !!item.href?.includes("/legal/") ||
    // The font page is a type specimen that stays English.
    !!item.href?.endsWith("/font") ||
    item.action === "settings" ||
    item.action === "design" ||
    item.action === "device-preview"
  )
}

)

  // The rows split where a group header shows: for results in grouped mode, and always over the
  // empty search's suggestions. Each labelled part is a listbox group, so screen readers name it.
  const sections = createMemo(() => {
    const labelled = !query().trim() || grouped()
    return rows().reduce<{ label?: SearchGroup; rows: { row: Row; index: number }[] }[]>((acc, row, index) => {
      const last = acc[acc.length - 1]
      if (last && (!labelled || last.label === row.group)) last.rows.push({ row, index })
      else acc.push({ label: labelled ? row.group : undefined, rows: [{ row, index }] })
      return acc
    }, [])
  })

  const look = createMemo(() => searchLook(siteSettings))

  createEffect(() => {
    void rows()
    setActive(0)
  })

  createEffect(() => {
    if (!open()) return
    const count = rows().length
    setSearchAnnouncement(
      query().trim()
        ? count === 0
          ? i18n.t("site.search.noResults")
          : count === 1
            ? i18n.t("site.search.result")
            : i18n.t("site.search.results", { count })
        : "",
    )
  })

  const index = async () => {
    const module = search() ?? (await import("./search-index"))
    if (!search()) {
      setItems(module.buildSearchIndex(i18n.t, language.route, language.locale(), !!props.onDesign))
      setSearch(module)
    }
    return module
  }

  const load = async () => {
    const module = await index()
    // Releases come from GitHub through the changelog's JSON; tried again on each open until they load.
    if (changelog().length > 0) return
    void fetch("/changelog.json")
      .then((response) => response.json())
      .then((data: { releases?: Parameters<SearchModule["changelogItems"]>[0] }) =>
        setChangelog(module.changelogItems(data.releases ?? [], language.route)),
      )
      .catch(() => undefined)
  }

  // How many results showed for how many characters; never what was typed.
  const searched = () => ({ results: rows().length, query_len: query().trim().length })

  const show = (via: SearchVia) => {
    if (open() && !closing()) return
    report({ name: "search.opened", action: "opened", target: via, properties: { kind: "site" } })
    chosen = false
    clearTimeout(closeTimer)
    setClosing(false)
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : undefined
    setRecent(readRecent())
    setQuery("")
    setOpen(true)
    setSearchShown(true)
    void load()
    queueMicrotask(() => input?.focus())
  }

  const close = (restore = true) => {
    if (!open() || closing()) return
    if (!chosen) report({ name: "search.closed", action: "dismissed", target: "", properties: searched() })
    const instant = siteSettings.searchMotion === "none" || matchMedia("(prefers-reduced-motion: reduce)").matches
    const finish = () => {
      setOpen(false)
      setClosing(false)
    }
    // Closing first, so the focus trap lets focus go back.
    setClosing(true)
    setSearchShown(false)
    if (restore && opener?.isConnected && opener !== document.body) opener.focus({ preventScroll: true })
    // Nothing had focus before: leave the field, so "/" opens the search again at once.
    if (restore && (!opener?.isConnected || opener === document.body)) input?.blur()
    if (instant) return finish()
    closeTimer = setTimeout(finish, 120)
  }

  const remember = (item: SearchItem, text: string) => {
    const current = readRecent()
    const next = {
      items:
        item.group === "Recent"
          ? current.items
          : [item.id, ...current.items.filter((id) => id !== item.id)].slice(0, 5),
      queries: text ? [text, ...current.queries.filter((value) => value !== text)].slice(0, 3) : current.queries,
    }
    localStorage.setItem(recentKey, JSON.stringify(next))
  }

  const run = (row: Row, newTab: boolean) => {
    if (row.query) {
      setQuery(row.query)
      input?.focus()
      return
    }
    const item = row.result.item
    chosen = true
    report({
      name: "search.selected",
      action: "selected",
      target: resultTarget(item),
      properties: { rank: rows().indexOf(row) + 1, ...searched() },
    })
    remember(item, query().trim())
    if (item.action && item.action !== "brand-assets") return act(item.action)
    if (!item.href) return
    const url = new URL(item.href, window.location.origin)
    if (newTab || url.origin !== window.location.origin) {
      window.open(url.href, "_blank", "noopener")
      if (!newTab) close()
      return
    }
    if (item.action === "brand-assets") {
      close()
      const link = Object.assign(document.createElement("a"), {
        href: item.href,
        download: "romacode-brand-assets.zip",
      })
      link.click()
      return
    }
    close(false)
    const path = trim(url.pathname)
    if (path !== trim(window.location.pat"#;

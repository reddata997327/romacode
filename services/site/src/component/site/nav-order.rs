//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/nav-order.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import "./nav-order.css"
//   import { createSignal, onCleanup } from "solid-js"
//   import { designMode } from "./design-copy"
//   import { historyGroup } from "./history"
//   import { createVersions } from "./versions"
//   import {
//   import { navFlags } from "./nav-config"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const navList_SOURCE: &str = r#"(): NavEntry[] => {
  const order = draft()
  const config = siteSettings.navConfig
  if (!order) return config
  return order.flatMap((id) => config.filter((entry) => entry.id === id))
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const navSorting_SOURCE: &str = r#"() => draft() !== undefined"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn navConfigChanged() {
    // return JSON.stringify(siteSettings.navConfig) !== JSON.stringify(defaultNavConfig())
}
pub fn resetNav() {
    // setSiteSetting("navConfig", defaultNavConfig())
}
pub fn setNavVisible(_id: String, _visible: bool) {
    // setSiteSetting(
    //     "navConfig",
    //     siteSettings.navConfig.map((entry) => (entry.id === id ? { ...entry, visible } : entry)),
    //   )
}
pub fn navSavedLabel(_entry: NavEntry, _locale: String) {
    // if (!entry?.label) return undefined
    //   return entry.id.startsWith("custom-") || locale === "en" ? entry.label : undefined
}
pub fn setNavLabel(_id: String, _text: String, _fallback: String) {
    // // Renaming is Design mode's, which is development only.
    //   if (!import.meta.env.DEV) return
    //   // Pasted text can carry line breaks and zero-width characters; it renders on one line.
    //   const label = text
    //     .replace(/[\u200b\u2060]/g, "")
    //     .replace(/\s+/g, " ")
    //     .trim()
    //   const custom = id.startsWith("custom-")
    //   if (custom && !label) return
    //   setSiteSetting(
    //     "navConfig",
    //     siteSettings.navConfig.map((entry) => {
    //       if (entry.id !== id) return entry
    //       if (custom || (label && label !== fallback)) return { ...entry, label }
    //       return Object.fromEntries(Object.entries(entry).filter((field) => field[0] !== "label")) as NavEntry
    //     }),
    //   )
    // }
    //
    // /** Deletes an item from the nav; it keeps its place in the list so it can be added back. * /
    // export function removeNavItem(id: string) {
    //   setSiteSetting(
    //     "navConfig",
    //     siteSettings.navConfig.map((entry) => (entry.id === id ? { ...entry, removed: true } : entry)),
    //   )
    // }
    //
    // /** Adds a deleted item back, shown, where it was. * /
    // export function restoreNavItem(id: string) {
    //   setSiteSetting(
    //     "navConfig",
    //     siteSettings.navConfig.map((entry) =>
    //       entry.id === id
    //         ? (Object.fromEntries(
    //             Object.entries({ ...entry, visible: true }).filter((field) => field[0] !== "removed"),
    //           ) as NavEntry)
    //         : entry,
    //     ),
    //   )
    // }
    //
    // /** Adds a link of your own at the end of the nav. A URL with no scheme or leading slash is https. * /
    // export function addCustomNavItem(label: string, url: string) {
    //   const text = label.trim()
    //   const link = url.trim()
    //   if (!text || !link) return false
    //   const href = /^([a-z][a-z0-9+.-]*:|\/|#)/i.test(link) ? link : `https://${link}`
    //   setSiteSetting("navConfig", [
    //     ...siteSettings.navConfig,
    //     { id: `custom-${Date.now().toString(36)}`, visible: true, label: text, href },
    //   ])
    //   return true
    // }
    //
    // /** The deleted items, to add back (known ones by their own label, custom links by theirs). * /
    // export const removedNavItems = () => siteSettings.navConfig.filter((entry) => entry.removed)
    //
    // type CustomItem = { id: string; label: string; href: string; arrow: boolean; external: boolean; company: boolean }
    // const customItems = new Map<string, CustomItem>()
    //
    // // ... (truncated 50 lines)
}
pub fn removeNavItem(_id: String) {
    // setSiteSetting(
    //     "navConfig",
    //     siteSettings.navConfig.map((entry) => (entry.id === id ? { ...entry, removed: true } : entry)),
    //   )
}
pub fn restoreNavItem(_id: String) {
    // setSiteSetting(
    //     "navConfig",
    //     siteSettings.navConfig.map((entry) =>
    //       entry.id === id
    //         ? (Object.fromEntries(
    //             Object.entries({ ...entry, visible: true }).filter((field) => field[0] !== "removed"),
    //           ) as NavEntry)
    //         : entry,
    //     ),
    //   )
}
pub fn addCustomNavItem(_label: String, _url: String) {
    // const text = label.trim()
    //   const link = url.trim()
    //   if (!text || !link) return false
    //   const href = /^([a-z][a-z0-9+.-]*:|\/|#)/i.test(link) ? link : `https://${link}`
    //   setSiteSetting("navConfig", [
    //     ...siteSettings.navConfig,
    //     { id: `custom-${Date.now().toString(36)}`, visible: true, label: text, href },
    //   ])
    //   return true
}
pub const removedNavItems_SOURCE: &str = r#"() => siteSettings.navConfig.filter((entry) => entry.removed)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn navCustomItems(_config: Vec<String /* readonly NavEntry */>) {
    // return config.flatMap((entry) => {
    //     if (!entry.href || !entry.label) return []
    //     const key = `${entry.id} ${entry.label} ${entry.href}`
    //     const cached = customItems.get(key)
    //     if (cached) return [cached]
    //     const external = /^[a-z][a-z0-9+.-]*:/i.test(entry.href) && !entry.href.startsWith(window.location.origin)
    //     const item = { id: entry.id, label: entry.label, href: entry.href, arrow: external, external, company: false }
    //     customItems.set(key, item)
    //     return [item]
    //   })
}
pub const navVersions_SOURCE: &str = r#"/* @__PURE__ */ createVersions<NavEntry[]>({
  versions: () => siteSettings.navVersions,
  active: () => siteSettings.navVersion,
  current: () => siteSettings.navConfig,
  base: defaultNavConfig,
  // Built in, next to Default: a shorter, even list (products as Apps, Subscriptions as Plans, the Console's
  // enterprise page as Teams).
  presets: () => [
    {
      id: "short-and-even",
      name: "Version 3 · Short and even",
      config: [
        { id: "docs", visible: true },
        { id: "products", visible: true, label: "Apps" },
        { id: "data", visible: true },
        { id: "console", visible: true },
        { id: "models", visible: true },
        { id: "subscriptions", visible: true, label: "Plans" },
        { id: "enterprise", visible: true, label: "Teams" },
        { id: "changelog", visible: false },
        { id: "github", visible: false },
      ],
    },
  ],
  write: (change, label) =>
    animateNav(() =>
      historyGroup(() => {
        if (change.versions) setSiteSetting("navVersions", change.versions)
        if (change.active) setSiteSetting("navVersion", change.active)
        if (change.current) setSiteSetting("navConfig", change.current)
      }, label),
    ),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn animateNav(_change: String /* () => void */) {
    // if (reduced()) return change()
    //   const before = new Map(
    //     [...lists].flatMap((list) =>
    //       [...list.querySelectorAll<HTMLElement>(":scope > li")]
    //         .filter((li) => li.offsetHeight > 0)
    //         .map((li) => [li, li.getBoundingClientRect().top] as const),
    //     ),
    //   )
    //   change()
    //   before.forEach((top, li) => {
    //     if (!li.isConnected || li.offsetHeight === 0) return
    //     const delta = top - li.getBoundingClientRect().top
    //     if (Math.abs(delta) < 1) return
    //     li.animate([{ transform: `translateY(${delta}px)` }, { transform: "none" }], { duration: 220, easing: ease })
    //   })
}
pub fn sortableNav(_list: HTMLUListElement) {
    // // Design mode is development only.
    //   if (!import.meta.env.DEV) return
    //   const state: { drag?: Drag
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The primary nav's items as Design mode edits them (settings navConfig): drag an item or focus it
 * and press ⌥↑/⌥↓ to move it, the eye beside it to show or hide it, and click its label to rename
 * it. Every known item renders (hidden ones only show in Design mode, dimmed), so the nav renders
 * the saved list once the settings load; before that, the pre-paint script writes navConfigRules
 * (flex `order`, visibility, numbers and labels) so a saved list shows on first paint.
 */



export { navDefaults, normalizeNavConfig }

// While an item is being dragged, the draft order drives the nav instead of the saved one.
const [draft, setDraft] = createSignal<string[]>()

/** The list the nav shows now: the saved one, in the draft order while an item is dragged. */
/** True while a nav item is being dragged (Design mode hides its hover outline meanwhile). */
/** The item whose label is being renamed in Design mode. */
export const [navEditing, setNavEditing] = createSignal<string>()







/**
 * An entry's saved label for the given locale. Renamed known items are English text, so they only
 * apply in English; a custom link has no translated label, so its label applies everywhere.
 */


/**
 * Saves a new label; an empty one, or the default label, goes back to the default. A custom link
 * has no default, so an empty label keeps the one it has.
 */
 return
      li.animate([{ transform: `translateY(${delta}px)` }, { transform: "none" }], { duration: 200, easing: ease })
    })
  }

  // The item's top in the viewport as laid out, ignoring transforms (its own and the FLIP ones).
  function slot(li: HTMLElement) {
    const parent = li.offsetParent
    if (!parent) return li.getBoundingClientRect().top
    return parent.getBoundingClientRect().top + parent.clientTop + li.offsetTop - parent.scrollTop
  }

  function follow(drag: Drag) {
    const li = find(drag.id)
    if (!li) return
    // Where it would land: past the middle of each peer the pointer has crossed.
    const index = peers(drag.id)
      .filter((other) => other !== drag.id)
      .filter((other) => {
        const element = find(other)
        return !!element && slot(element) + element.offsetHeight / 2 < drag.y
      }).length
    place(drag.id, index, false)
    li.style.transform = `translateY(${drag.y - drag.grab - slot(li)}px)`
  }

  function settle(id: string) {
    const li = find(id)
    if (!li) return
    const from = li.style.transform
    li.style.transform = ""
    delete li.dataset.navLifted
    if (from && !reduced()) li.animate([{ transform: from }, { transform: "none" }], { duration: 180, easing: ease })
  }

  function end(commit: boolean) {
    const drag = state.drag
    state.drag = undefined
    document.removeEventListener("pointermove", move)
    document.removeEventListener("pointerup", up)
    document.removeEventListener("pointercancel", cancel)
    document.removeEventListener("keydown", escape, true)
    if (!drag?.lifted) return
    // The click that ends a drag doesn't follow the link or start a rename.
    state.swallow = true
    setTimeout(() => (state.swallow = false), 0)
    const order = draft()
    if (commit && order) setSiteSetting("navConfig", reorder(order))
    setDraft(undefined)
    settle(drag.id)
    const position = `position ${ids().indexOf(drag.id) + 1} of ${ids().length}`
    announce(commit ? `${label(drag.id)}, ${position}.` : `Cancelled. ${label(drag.id)} is back at ${position}.`)
  }

  const move = (event: PointerEvent) => {
    const drag = state.drag
    if (!drag || event.pointerId !== drag.pointer) return
    drag.y = event.clientY
    if (!drag.lifted && Math.hypot(event.clientX - drag.from.x, event.clientY - drag.from.y) < threshold) return
    if (!drag.lifted) {
      const li = find(drag.id)
      if (!li) return end(false)
      drag.lifted = true
      drag.grab = drag.from.y - slot(li)
      li.dataset.navLifted = ""
      setDraft(navList().map((entry) => entry.id))
    }
    event.preventDefault()
    follow(drag)
  }
  const up = (event: PointerEvent) => {
    if (event.pointerId === state.drag?.pointer) end(true)
  }
  const cancel = (event: PointerEvent) => {
    if (event.pointerId === state.drag?.pointer) end(false)
  }
  const escape = (event: KeyboardEvent) => {
    if (event.key !== "Escape" || !state.drag?.lifted) return
    // Design mode stays on: the Escape only cancels the drag.
    event.preventDefault()
    event.stopImmediatePropagation()
    end(false)
  }

  const down = (event: PointerEvent) => {
    const target = event.target as Element
    const li = target.closest<HTMLElement>("li[data-nav-id]")
    if (!designMode() || event.button !== 0 || !li || state.drag || target.closest("button, input, [contenteditable]"))
      return
    state.drag = {
      id: li.dataset.navId ?? "",
      start: navList().map((entry) => entry.id),
      pointer: event.pointerId,
      from: { x: event.clientX, y: event.clientY },
      y: event.clientY,
      grab: 0,
      lifted: false,
    }
    document.addEventListener("pointermove", move)
    document.addEventListener("pointerup", up)
    document.addEventListener("pointercancel", cancel)
    document.addEventListener("keydown", escape, true)
  }
  const click = (event: MouseEvent) => {
    if (state.swallow) {
      state.swallow = false
      event.preventDefault()
      event.stopPropagation()
      return
    }
    // Design mode: a click on a label renames the item instead of following the link.
    const target = event.target as Element
    const li = target.closest<HTMLElement>("li[data-nav-id]")
    const label = target.closest<HTMLElement>('[data-slot="label"]')
    if (!designMode() || !li || !label) return
    event.preventDefault()
    event.stopPropagation()
    // A click inside the label being renamed places the caret.
    if (navEditing() === li.dataset.navId) return
    setNavEditing(li.dataset.navId)
    queueMicrotask(() => {
      label.focus()
      window.getSelection()?.s"#;

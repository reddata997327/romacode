//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/nav-config.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { siteLinks } from "./links"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn navSequence(_items: Vec<String /* readonly T */>, _config: Vec<String /* readonly { id: string } */>, _grouped: bool) {
    // const rank = (item: T) => {
    //     const index = config.findIndex((entry) => entry.id === item.id)
    //     return index < 0 ? config.length + items.indexOf(item) : index
    //   }
    //   const sorted = [...items].sort((a, b) => rank(a) - rank(b))
    //   if (!grouped) return sorted
    //   return [...sorted.filter((item) => !item.company), ...sorted.filter((item) => item.company)]
}
// (translation of export `navConfigRules` fell back to source preservation: ';')
pub const NAVCONFIGRULES_ORIGINAL: &str = r#"export function navConfigRules(
  normalize: (defaults: readonly { id: string;"#;
pub const navFlags_SOURCE: &str = r#"siteLinks(
  (key) => key,
  (path) => path,
).nav.map((item) => ({ id: item.id, company: "company" in item }))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The primary nav's ordering and pre-paint rules, apart from nav-order.tsx (a component with its
// styles) so the pre-paint script (preload-settings.ts) and its test can import them.

type NavFlags = { id: string; company?: boolean }

/**
 * The items in the list's order. Settings › Nav groups "grouped" puts Anomaly's products after the
 * open source links. Returns the given items (the same objects), so a reorder moves them in place.
 * The pre-paint script inlines this function as source, so it may only use its arguments.
 */


/**
 * The pre-paint rules for a saved list. The server renders every item in the default list, so this
 * sets each one's flex `order`, shows or hides it (or a removed one), numbers the shown ones (the numbers are drawn
 * from `data-n`, so CSS can set them) and swaps in a renamed label (a spare span that shows it).
 * The pre-paint script inlines this function as source, so it may only use its arguments.
 */
 visible: boolean }[], saved: unknown) => NavEntryLike[],
  sequence: typeof navSequence,
  defaults: readonly { id: string; visible: boolean }[],
  items: readonly NavFlags[],
  s: { navConfig?: unknown; navGroups?: unknown },
) {
  const config = normalize(defaults, s.navConfig)
  const plain = defaults.map((item) => ({ id: item.id, visible: item.visible }))
  const same =
    config.length === plain.length &&
    config.every(
      (entry, index) =>
        entry.id === plain[index].id && entry.visible === plain[index].visible && !entry.label && !entry.removed,
    )
  if (same) return ""
  const grouped = s.navGroups === "grouped"
  const order = sequence(items, config, grouped)
  const entry = (id: string) => config.find((item) => item.id === id)
  const visible = (id: string) => !!entry(id)?.visible && !entry(id)?.removed
  const shown = order.filter((item) => visible(item.id))
  const scope = (id: string) => 'html [data-site] li[data-nav-id="' + id + '"]'
  // Renamed labels are English text, so they only replace the English labels.
  const english = (id: string) => 'html[data-locale="en"] [data-site] li[data-nav-id="' + id + '"]'
  const text = (value: string) => '"' + value.replace(/[\\"]/g, "\\$&").replace(/\n/g, " ") + '"'
  const group = order.findIndex((item) => item.company && visible(item.id))
  return (
    order
      .map((item, index) => {
        const current = entry(item.id)
        const show = visible(item.id)
        const label = current?.label
        return (
          scope(item.id) +
          "{order:" +
          (index * 2 + 2) +
          ";display:" +
          (show ? "list-item" : "none") +
          "}" +
          (show ? scope(item.id) + ' [data-slot="number"]::before{content:"' + (shown.indexOf(item) + 1) + '"}' : "") +
          (label
            ? english(item.id) +
              ' [data-slot="label"]{display:none}' +
              english(item.id) +
              ' [data-slot="label-preload"]{display:inline}' +
              english(item.id) +
              ' [data-slot="label-preload"]::before{content:' +
              text(label) +
              "}"
            : "")
        )
      })
      .join("") + (grouped && group >= 0 ? 'html [data-site] li[data-slot="group"]{order:' + (group * 2 + 1) + "}" : "")
  )
}

type NavEntryLike = { id: string; visible: boolean; label?: string; href?: string; removed?: boolean }

/** The nav items' ids and groups, for the pre-paint script (labels and links don't matter there). */"#;

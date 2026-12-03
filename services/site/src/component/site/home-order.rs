//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/home-order.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import "./home-order.css"
//   import { createEffect, createSignal, For, onCleanup, onMount, Show } from "solid-js"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const homeOrderScript_SOURCE: &str = r#"import.meta.env.DEV
  ? `(()=>{try{const s=JSON.parse(localStorage.getItem("romacode-site-settings-v3")||"null")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const homeOrderStyleId_SOURCE: &str = r#"styleId"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const homeOrderDefaultCss_SOURCE: &str = r#"orderRules(
  homeSections,
  {
    toolsOff: siteSettingsDefaults.toolsSection === "off",
    logosShown: siteSettingsDefaults.logoWall !== "off",
    logoDividers: siteSettingsDefaults.logoDividers === "on",
  },
  selectors,
  scope,
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const homeSorting_SOURCE: &str = r#"() => draft() !== undefined"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn useHomeOrder() {
    // // Production keeps no saved order: the server's style element already holds the default's rules.
    //   if (!import.meta.env.DEV) return
    //   onMount(() => {
    //     createEffect(() => write(draft() ?? siteSettings.homeOrder))
    //   })
}
pub fn homeOrderChanged() {
    // return siteSettings.homeOrder.some((id, index) => id !== homeSections[index])
}
pub fn resetHomeOrder() {
    // setSiteSetting("homeOrder", [...homeSections])
}
pub fn SectionHandles() {
    // const [present, setPresent] = createSignal<HomeSection[]>([])
    //   const [hovered, setHovered] = createSignal<HomeSection>()
    //   const [drag, setDrag] = createSignal<Drag>()
    //   const [message, setMessage] = createSignal("")
    //   const handles = new Map<HomeSection, HTMLButtonElement>()
    //   let line: HTMLDivElement | undefined
    //
    //   const visible = () => (draft() ?? siteSettings.homeOrder).filter((id) => present().includes(id))
    //   const position = (id: HomeSection) => visible().indexOf(id) + 1
    //   const announce = (text: string) => setMessage(text)
    //
    //   onMount(() => {
    //     const frame = { id: 0 }
    //     const tick = () => {
    //       // Sections hidden by a setting (display: none) get no handle.
    //       const ids = homeSections.filter((id) => find(id)?.getClientRects().length)
    //       if (ids.join() !== present().join()) setPresent(ids)
    //       const topbar = document.querySelector('[data-component="topbar"]')?.getBoundingClientRect()
    //       // The small-screen top bar sticks to the top of the window
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The order of the home sections below the hero. The page markup keeps its default order; a style
 * element gives each section a flex `order` (the content column is a flex column), so a saved
 * order applies before first paint (see homeOrderScript) and changes without re-rendering.
 */

// Direct children of the home page content. The logo row and the carousel are shared components,
// so they are matched by their own data-component.
const selectors: Record<HomeSection, string> = {
  // The row (Logo layout row styles) or the "section" layout's block, whichever is shown.
  logos: ':is([data-component="logo-wall"], [data-section="logos"])',
  products: '[data-component="products"]',
  what: '[data-section="what"]',
  getStarted: '[data-section="getStarted"]',
  byos: '[data-section="byos"]',
  tools: '[data-section="tools"]',
  // Open source proof as its own section moves with the stats, right after them.
  openSource: ':is([data-section="openSource"], [data-section="openSourceProof"])',
  console: '[data-section="console"]',
}

const labels: Record<HomeSection, string> = {
  logos: "Logo row",
  products: "Product carousel",
  what: "What is Romacode?",
  getStarted: "Get started",
  byos: "Bring your own subs",
  tools: "Bring your own tools",
  openSource: "Open source",
  console: "Console",
}

const scope = '[data-site][data-page="home"] [data-component="content"] > [data-slot="page"] > '
const styleId = "home-order"

type OrderOptions = { toolsOff: boolean; logosShown: boolean; logoDividers: boolean }

/**
 * The style rules for a section order: each section's flex `order`, then two fixes that depend on
 * what comes after the logo row.
 * - The logo row sets the carousel's top space when it comes right before it in the markup
 *   (logo-wall.css). Once the order puts something else between them, the carousel gets back its
 *   own top margin (3rem, products.css). The tools section counts only when it is on.
 * - Settings › Logo dividers "off" hides the drawn divider above the logo row and the one on top of
 *   whichever section follows it in this order. The border stays as wide (transparent), so the
 *   spacing doesn't change; the dither gradient's dots, drawn in pseudo-elements, are hidden.
 * homeOrderScript inlines this function as source, so it may only use its arguments.
 */
function orderRules(order: readonly string[], options: OrderOptions, sel: Record<string, string>, scope: string) {
  const visible = order.filter((id) => !(id === "tools" && options.toolsOff))
  const next = visible[visible.indexOf("logos") + 1]
  const dither = scope.replace("[data-site]", '[data-site][data-spacer="dither gradient"]')
  const quiet = (target: string) =>
    scope +
    target +
    "{border-top-color:transparent;border-image:none;background-image:none}" +
    dither +
    target +
    "::before," +
    dither +
    target +
    "::after{display:none}"
  return (
    order.map((id, index) => (sel[id] ? scope + sel[id] + "{order:" + (index + 1) + "}" : "")).join("") +
    (next === "products" ? "" : scope + sel.logos + ' + [data-component="products"]{margin-top:3rem}') +
    (options.logosShown && !options.logoDividers ? quiet(sel.logos) + (next && sel[next] ? quiet(sel[next]) : "") : "")
  )
}

/** Runs while the page is parsed: writes the saved order before the sections paint. Saved orders are
 * Design mode's, so the script is empty outside the development server.
 */
const o=s&&Array.isArray(s.homeOrder)?s.homeOrder:[];const ids=${JSON.stringify(homeSections)};const k=o.filter((id,i)=>ids.includes(id)&&o.indexOf(id)===i);const order=ids.reduce((o,id,i)=>{if(o.includes(id))return o;const b=ids.slice(0,i).reverse().find((x)=>o.includes(x));const at=b===undefined?0:o.indexOf(b)+1;return[...o.slice(0,at),id,...o.slice(at)]},k);const e=document.getElementById("${styleId}")||document.head.appendChild(Object.assign(document.createElement("style"),{id:"${styleId}"}));e.textContent=(${String(orderRules)})(order,{toolsOff:!!s&&s.toolsSection==="off",logosShown:!(s&&s.logoWall==="off"),logoDividers:!!s&&s.logoDividers==="on"},${JSON.stringify(selectors)},${JSON.stringify(scope)})}catch{}})()`
  : ""

/**
 * The default order's rules, rendered by the server as the style element the order lives in. The
 * markup's order isn't the default one (the logo row comes before the carousel in it), so without
 * these the sections would paint in markup order and move once the page's code writes the order
 * (production keeps no saved order, so this is the order it shows; in development the pre-paint
 * script and then the store rewrite the same element).
 */
// While a section is being moved, the draft order drives the page instead of the saved one.
const [draft, setDraft] = createSignal<HomeSection[]>()

/** True while a home section is being moved (Design mode hides its hover outline meanwhile). */
function write(order: readonly string[]) {
  const element =
    document.getElementById(styleId) ??
    document.head.appendChild(Object.assign(document.createElement("style"), { id: styleId }))
  element.textContent = orderRules(
    order,
    {
      toolsOff: siteSettings.toolsSection === "off",
      logosShown: siteSettings.logoWall !== "off",
      logoDividers: siteSettings.logoDividers === "on",
    },
    selectors,
    scope,
  )
}

/** Keeps the page's section order in step with Settings (call once from the home page). */






const reduced = () => window.matchMedia("(prefers-reduced-motion: reduce)").matches

function find(id: HomeSection) {
  return document.querySelector<HTMLElement>(scope + selectors[id])
}

/** Moves to `order` and slides every other section from where it was (FLIP). */
function reorder(order: HomeSection[], lifted?: HomeSection) {
  const before = new Map(
    order.flatMap((id) => {
      const element = find(id)
      return element && id !== lifted ? [[id, element.getBoundingClientRect().top] as const] : []
    }),
  )
  setDraft(order)
  write(order)
  if (reduce"#;

//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/site.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import "./site.css"
//   import "./rtl.css"
//   import { preloadSettings, themeScript } from "./preload-settings"
//   import "./locale-type.css"
//   import "./github-link.css"
//   import "./tap-targets.css"
//   import "./asset-buttons.css"
//   import { Link, Meta } from "@solidjs/meta"
//   import { A, useLocation, useNavigate } from "@solidjs/router"
//   import {
//   import { Dynamic, isServer } from "solid-js/web"
//   import { interLatin } from "./inter-fonts"
//   import { AgentIcon, Bracket, PersonIcon, ThemeCycle } from "./site-controls"
//   import logoLight from "../../asset/brand/romacode-logo-light.svg"
//   import logoDark from "../../asset/brand/romacode-logo-dark.svg"
//   import wordmarkLight from "../../asset/brand/romacode-wordmark-light.svg"
//   import wordmarkDark from "../../asset/brand/romacode-wordmark-dark.svg"
//   import { LanguagePicker } from "~/component/language-picker"
//   import { LanguageSheet } from "~/component/language-sheet"
//   import { useI18n } from "~/context/i18n"
//   import type { Key } from "~/i18n"
//   import { useLanguage } from "~/context/language"
//   import { LOCALES, strip } from "~/lib/language"
//   import { brandAssets } from "~/lib/media"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// (translation of export `Site` fell back to source preservation: ';')
pub const SITE_ORIGINAL: &str = r#"export function Site(props: {
  page: string
  children: JSX.Element
  /** Page-specific settings for each section of the settings panel. */
  settings?: (section: SettingsSectionID) => JSX.Element
  /** Replaces the numbered primary nav, for example with the docs navigation. */
  nav?: JSX.Element
  /** The current page in `nav`, shown on the button that opens it on small screens. */
  navLabel?: string
  /** A right-hand sidebar, the same width as the left one. */
  aside?: JSX.Element
  /**
   * Leaves out the nav, the small-screen top bar and the footer: the page draws its own world and
   * gets only the logo (top-left) and the theme controls (fixed bottom-left).
   */
  bare?: boolean
  /**
   * The page as Markdown: `href` serves it to agents, `source` renders it in place of the page
   * when the reader turns on the Markdown view.
   */
  markdown?: { href: string;"#;
pub type SettingsSectionID = String /* | "theme"
  | "nav"
  | "hero"
  | "logos"
  | "carousel"
  | "sections"
  | "product"
  | "video"
  | "docs"
  | "footer"
  | "search"
  | "other"
  | "arcade" */; // original: type SettingsSectionID = | "theme"
  | "nav"
  | "hero"
  | "logos"
  | "carousel"
  | "sections"
  | "product"
  | "video"
  | "docs"
  | "footer"
  | "search"
  | "other"
  | "arcade"
pub fn SettingsSelect(_props______label__string___options__readonly_T_____value__T___onChange___value__T_____void__: String) {
    // return (
    //     <label data-slot="setting">
    //       <span>{props.label}</span>
    //       <select
    //         value={props.value}
    //         onChange={(event) => {
    //           const option = props.options.find((item) => item === event.currentTarget.value)
    //           if (option) props.onChange(option)
    //         }}
    //       >
    //         <For each={props.options}>{(option) => <option value={option}>{option}</option>}</For>
    //       </select>
    //     </label>
    //   )
}
pub fn SettingsSlider(_props______label__string___unit__string___min__number___max__number___step__number___value__number___onInput___value__number_____void__: String) {
    // return (
    //     <label data-slot="setting" data-kind="slider">
    //       <span>{props.label}</span>
    //       <input
    //         type="range"
    //         min={props.min}
    //         max={props.max}
    //         step={props.step}
    //         value={props.value}
    //         onInput={(event) => props.onInput(Number(event.currentTarget.value))}
    //       />
    //       <output>
    //         {props.value}
    //         {props.unit}
    //       </output>
    //     </label>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The shared nav menus in the site's colours.







// Development tools: the settings panel (downloaded the first time Settings opens), Design mode and
// the device preview. Production builds leave them out, shortcuts and all.
const SettingsPanel = import.meta.env.DEV ? lazy(() => import("./settings-panel")) : undefined
const DesignMode = import.meta.env.DEV ? lazy(() => import("./design-mode")) : undefined
const DevicePreview = import.meta.env.DEV ? lazy(() => import("./device-preview")) : undefined
// The announcement's "banner" style, where it can open: production renders the default settings, so
// while they keep it off the banner, its scripts and its CSS leave the build.
const SiteBanner =
  import.meta.env.DEV || (siteSettings.homeAnnouncement === "on" && siteSettings.announcementStyle === "banner")
    ? lazy(() => import("./site-banner").then((module) => ({ default: module.SiteBanner })))
    : undefined

// A nav item as the nav renders it: a known one (links.ts) or a custom link (nav-order.tsx).
type NavItemView = { id: string; label: string; href: string; arrow: boolean; external: boolean; company: boolean }

// Pages of this site that render client-side on the development server (production hydrates none,
// static/routes.ts); everything else keeps a full page load. The docs (/docs) are served separately,
// and /download redirects on the server.
const clientPages = /^\/(?:desktop|mobile|terminal|sdk|changelog(?:\/v\d[\w.+-]*)?|brand|press|legal(?:\/.*)?)?\/?$/
function clientPage(pathname: string) {
  return clientPages.test(strip(pathname))
}
// The full page loads a link here can lead to on this domain (this site's pages, in any language,
// the docs and Stats), fetched once the pointer rests on the link so the page opens sooner. The
// development server prefetches none of the site's pages.
// Only addresses that are safe to request ahead of time: never the Console or a download, and never a
// language link (hreflang), whose page sets the language cookie. Browsers without Speculation Rules
// ignore it.
const speculationRules = JSON.stringify({
  prefetch: [
    {
      source: "document",
      eagerness: "moderate",
      where: {
        and: [
          {
            href_matches: [
              "{/:locale}?/extensions/*",
              // The home page is "/" and "/ja", not "/ja/".
              ...(import.meta.env.DEV
                ? []
                : staticPaths.flatMap((path) =>
                    path === "/" ? ["/", `/:locale(${LOCALES.join("|")})`] : [`{/:locale}?${path}`],
                  )),
              "/docs{/*}?",
              "/data{/*}?",
            ],
          },
          { not: { selector_matches: "[hreflang]" } },
        ],
      },
    },
  ],
})

// The tooltips match status.github.com/reddata997327/romacode's headlines. The label is only "Normal" or "Status".
const statusHeadline = {
  operational: "site.status.operationalHeadline",
  degraded: "site.status.degradedHeadline",
  outage: "site.status.outageHeadline",
  unknown: "site.status.unknownHeadline",
} as const satisfies Record<ServiceStatus, Key>
// Preview-only bar sequences, oldest first; the last bar is the current state.
const statusSamples: Record<Exclude<(typeof statusPreviews)[number], "live">, ServiceStatus[]> = {
  operational: ["operational", "operational", "operational", "operational", "operational", "operational"],
  degraded: ["operational", "operational", "operational", "operational", "operational", "degraded"],
  outage: ["operational", "operational", "operational", "operational", "degraded", "outage"],
  mixed: ["operational", "operational", "operational", "degraded", "operational", "operational"],
  unknown: ["unknown", "unknown", "unknown", "unknown", "unknown", "unknown"],
}

/**
 * Shared layout for the new marketing pages: fixed sidebar with the logo and primary nav, the
 * content column, the footer whose secondary nav scrolls up under the sidebar, and the
 * development settings panel. Pages render their sections as children.
 */
// Set after the first page mounts in the browser. Pages reached by in-place navigation then fade
// their content in; the first load paints immediately.
let navigated = false

 source: (pages: MarkdownPages) => string }
  /**
   * Fixed docs component options (data-docs-variants) instead of the reader's Settings › docsVariants,
   * for a reference page that must always show the locked set (/dev/docs).
   */
  docsVariants?: string
  /**
   * Stands in for the status API's answer (`undefined` as a failed fetch), for the gallery of status
   * states (/dev/components#sidebar-status). Overrides Settings › Status preview.
   */
  status?: () => ServiceStatus[] | undefined
}) {
  const i18n = useI18n()
  const language = useLanguage()
  const location = useLocation()
  const navigate = useNavigate()
  // The page-change fade, except when a carousel card is growing into this page: the view
  // transition is then the only motion.
  const enter = !isServer && navigated && !document.documentElement.hasAttribute("data-card-grow")
  const routed = !isServer && navigated
  onMount(() => (navigated = true))
  // The page runs under the notch and home indicator; edge elements pad by the safe-area insets.
  useViewportCover()
  // Read the saved theme before the first client render so hydration doesn't flip it back to
  // "system" for a frame. The inline script below applies it even earlier, before first paint.
  const [theme, setTheme] = createSignal<(typeof themes)[number]>(
    isServer ? "system" : (themes.find((item) => item === localStorage.getItem("romacode-theme")) ?? "system"),
  )
  // The browser bar colour: the open banner's blue while it covers the top of the screen, the letters
  // bar's while it fills the bottom, else the page's background in the scheme the tag's media query
  // stands for (or the chosen theme's).
  const themeColor = (scheme: "light" | "dark") =>
    bannerTopColor() ??
    lettersBlue() ??
    ((theme() === "system" ? "#;

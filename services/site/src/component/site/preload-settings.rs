//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/preload-settings.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { navConfigRules, navFlags, navSequence } from "./nav-config"
//   import { monoFontPreloads } from "./mono-fonts"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const preloadSettings_SOURCE: &str = r#"import.meta.env.PROD
  ? ""
  : `(()=>{try{const saved=(${String(migrateSettings)})(JSON.parse(localStorage.getItem("romacode-site-settings-v3")||"null"),${JSON.stringify(docsVariantRecommended)})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const themeScript_SOURCE: &str = r#"(settings: boolean) =>
  `(()=>{const t=localStorage.getItem("romacode-theme")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn defaultRootAttributes() {
    // // The root as production renders it: every settings attribute present, docs variants not fixed.
    //   const root = { hasAttribute: (name: string) => name !== "data-docs-fixed" } as unknown as HTMLElement
    //   return Object.fromEntries(
    //     preloadRules
    //       .filter((rule) => rule[0] === "" && rule[1].startsWith("data-"))
    //       .map((rule) => {
    //         const value = rule[2](siteSettingsDefaults, root, siteSettingsDefaults)
    //         return [rule[1], value === undefined ? null : String(value)]
    //       }),
    //   )
}
pub fn defaultScopedAttributes() {
    // // A rule that reads the element (or the address) depends on more than the settings.
    //   const element = new Proxy({} as HTMLElement, {
    //     get: () => {
    //       throw new Error("reads the element")
    //     },
    //   })
    //   const evaluate = (rule: (typeof preloadRules)[number]) => {
    //     try {
    //       const value = rule[2](siteSettingsDefaults, element, siteSettingsDefaults)
    //       return [value === undefined
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The server always renders the default settings, and hydration keeps the server's attributes, so
// saved settings would otherwise only show once the page's code has loaded, resizing the title, the
// logo row and the cards a moment after first paint. Each rule repeats one binding, keyed by the
// element's selector ("" is the site root); names starting with "data-" are attributes, the rest
// inline styles, and `undefined` removes them. The functions are inlined into the pre-paint script
// as source, so they may only use their arguments.
const preloadRules: [string, string, (s: SiteSettings, el: HTMLElement, d: SiteSettings) => unknown][] = [
  ["", "data-popover", (s) => s.popover],
  ["", "data-spacer", (s, el) => (el.hasAttribute("data-spacer") ? s.spacer : undefined)],
  ["", "data-hero-install", (s, el) => (el.hasAttribute("data-hero-install") ? s.heroInstall : undefined)],
  [
    "",
    "data-home-announcement",
    (s, el) => (el.hasAttribute("data-home-announcement") ? s.homeAnnouncement : undefined),
  ],
  ["", "data-logo", (s) => s.logo],
  ["", "font-weight", (s) => s.bodyWeight],
  // monoFontChoice (mono-fonts.ts), repeated.
  [
    "",
    "--mono-choice",
    (s) => (s.monoFont === "OpenMono" ? undefined : `"${String(s.monoFont).replace(/["\\]/g, "")}",`),
  ],
  ["", "--selection-alpha", (s) => `${s.selectionOpacity}%`],
  ["", "--voice-orb-shadow", (s) => s.voiceOrbShadow / 100],
  ["", "--hero-scale", (s) => s.heroSize / 100],
  ["", "data-selection", (s) => (s.selection === "muted blue" ? "muted" : undefined)],
  ["", "data-blue", (s) => (s.linkBlue === "console" ? undefined : s.linkBlue)],
  ["", "data-dark-blue", (s) => (s.darkBlue === "4f8bff" ? undefined : s.darkBlue)],
  ["", "data-logo-size", (s) => (s.logoScale === "current" ? undefined : s.logoScale)],
  ["", "data-menu-active", (s) => s.menuActive.replace(" ", "-")],
  ["", "data-menu-color", (s) => s.menuColor],
  ["", "data-button-hover", (s) => (s.buttonHover === "ring" ? undefined : s.buttonHover.replace(" + ", "-"))],
  ["", "data-product-button", (s) => (s.productButton === "grey" ? undefined : s.productButton)],
  ["", "data-product-badges", (s) => (s.productBadges === "show" ? "show" : undefined)],
  ["", "data-menu-align", (s) => (s.menuAlign === "edge" ? "edge" : undefined)],
  ["", "data-wide-align", (s) => (s.wideAlign === "left" ? "left" : undefined)],
  ["", "data-nav-numbers", (s) => (s.navNumbers === "1" ? "1" : undefined)],
  ["", "data-docs-nav", (s) => s.docsNav],
  ["", "data-section-menu", (s) => s.sectionMenuStyle],
  [
    "",
    "data-docs-variants",
    // A page that fixes its docs options (/dev/docs, data-docs-fixed) keeps the server's value. The
    // build's default-attributes pass (css-variants.ts) hands in a stub without getAttribute.
    (s, el) =>
      el.hasAttribute("data-docs-fixed") && typeof el.getAttribute === "function"
        ? el.getAttribute("data-docs-variants")
        : Object.entries(s.docsVariants)
            .filter((entry) => entry[1] !== "1")
            .map((entry) => entry[0] + "-" + entry[1])
            .join(" ") || undefined,
  ],
  ["", "data-status-bars", (s) => s.statusBars],
  ["", "data-logo-menu-hover", (s) => s.logoMenuHover],
  ["", "data-light-bg", (s) => (s.lightBackground === "#fbfbfb" ? undefined : s.lightBackground.slice(1))],
  ["", "data-sidebar", (s) => (s.sidebar === "fifth column" ? "column" : undefined)],
  ['[data-slot="logo"]', "data-variant", (s) => s.logo],
  // The architect print's label case; ?labels= on a legal page overrides it (legal.tsx).
  [
    '[data-component^="legal-print-"]',
    "data-label-case",
    (s) => (new URLSearchParams(location.search).get("labels") === "upper" ? "upper" : s.architectLabelCase),
  ],
  // The architect cover's pattern; ?pattern= (an id or playground params) overrides it (legal.tsx).
  [
    '[data-component="legal-print-cover"]',
    "data-pattern",
    (s) => (new URLSearchParams(location.search).get("pattern") ? "custom" : s.architectPattern),
  ],
  ['nav[data-component="nav"]', "data-variant", (s) => s.nav],
  ['[data-component="hero"][data-design~="hero"]', "data-variant", (s) => s.hero],
  ['[data-section="openSource"]', "data-oss-variant", (s) => s.ossVariant],
  ['[data-component="announcement"]', "data-style", (s) => s.announcementStyle],
  ['[data-component="announcement-banner"]', "data-label", (s) => s.bannerLabel],
  ['[data-component="provider-logos"]', "data-variant", (s) => s.providerLogos],
  ['section[data-section="getStarted"]', "data-style", (s) => s.getStartedStyle],
  ['section[data-section="what"]', "data-phone-features", (s) => s.phoneFeatures],
  ['section[data-section="byos"]', "data-style", (s) => s.subsStyle],
  ["", "data-banner", (s) => (s.homeAnnouncement === "on" && s.announcementStyle === "banner" ? "" : undefined)],
  ['[data-component="hero-install"][data-mode="row"]', "data-style", (s) => s.installRowStyle],
  ['[data-component="hero"][data-design~="hero"]', "data-title-size", (s) => s.heroTitleSize],
  ['h1[data-component="page-title"]', "data-sticky", (s) => (s.stickyTitle === "off" ? undefined : s.stickyTitle)],
  ['[data-component="hero"][data-design~="hero"] p[data-width]', "data-width", (s) => s.subtitleWidth.charAt(0)],
  ['[data-component="logo-wall"]', "--logo-opacity", (s) => s.logoOpacity / 100],
  ['[data-component="logo-wall"]', "display", (s) => (s.logoWall === "off" ? "none" : undefined)],
  ['[data-component="docs-version-notice"]', "data-variant", (s) => s.docsVersionNotice],
  ['[data-component="products"]', "data-tone", (s) => s.cardTone],
  ['[data-page="brand"] [data-component="badges"]', "data-style", (s) => s.badgeFont],
  ['[data-page="brand"] [data-component="badges"]', "data-layout", (s) => s.badgeLayout],
  ['[data-page="brand"] [data-component="badges"]', "data-tab-style", (s) => s.badgeTabStyle],
  ['[data-component="products"]', "data-card-info", (s) => s.cardInfo],
  ['[data-component="products"]', "data-phone-co"#;

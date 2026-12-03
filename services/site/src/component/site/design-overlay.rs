//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/design-overlay.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createEffect, createMemo, createSignal, For, onCleanup, onMount, Show } from "solid-js"
//   import {
//   import { homeOrderChanged, homeSorting, resetHomeOrder, SectionHandles } from "./home-order"
//   import { navConfigChanged, navSorting, resetNav } from "./nav-order"
//   import { navVersionsBusy } from "./nav-versions"
//   import { productsOrderChanged, productsSorting, resetProductsOrder } from "./products-order"
//   import { videoSetIds } from "./videos"
//   import { monoFontLabel, monoFontOptions } from "./mono-font-options"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn DesignOverlay() {
    // const [target, setTarget] = createSignal<Element>()
    //   const [box, setBox] = createSignal<Box | undefined>(undefined, { equals: sameBox })
    //   const [copied, setCopied] = createSignal(false)
    //   const controls = createMemo(() => {
    //     const element = target()
    //     return element ? controlsFor(element) : []
    //   })
    //   const customCount = () => Object.values(copy.custom).reduce((sum, list) => sum + list.length, 0)
    //   let panel: HTMLDivElement | undefined
    //
    //   onMount(() => {
    //     const inPanel = (node: EventTarget | null) => node instanceof Node && !!panel?.contains(node)
    //     const owner = (node: EventTarget | null) => (node instanceof Element ? node.closest(selector) : null)
    //     // The element that was selected when the pointer went down: copy is edited on the click only
    //     // once it is selected, so a first tap on a touch screen just selects it.
    //     const armed: { element?: Element } = {}
    //
    //     // Hover intent, so the pointer can travel from an element to its controls. Leaving the element
    //     // keeps it selected for a grace period, and while the pointer heads for the controls (inside
    //     // the corridor from where it left the element to the controls, and getting closer) other
    //     // elements it crosses are ignored. Inside the element, nested elements switch at once.
    //     const intent: { anchor?: { x: number
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Control = {
  label: string
  values: () => readonly string[]
  index: () => number
  select: (index: number) => void
  /** Set for copy, where the current option may be one you added. */
  remove?: { allowed: () => boolean; run: () => void }
}

function setting<K extends keyof SiteSettings>(
  key: K,
  label: string,
  options: () => readonly SiteSettings[K][],
): Control {
  return {
    label,
    values: () => options().map(String),
    index: () => options().indexOf(siteSettings[key]),
    select: (index) => setSiteSetting(key, options()[index]),
  }
}

// One control per docs content component (docs-variants.css): data-design="docs-callout" and so on.
function docsVariant(key: DocsVariantKey): Control {
  return {
    label: `Docs ${docsVariantComponents[key].toLowerCase()}`,
    values: () => docsVariantOptionsFor(key),
    index: () => docsVariantOptionsFor(key).indexOf(siteSettings.docsVariants[key]),
    select: (index) =>
      setSiteSetting("docsVariants", { ...siteSettings.docsVariants, [key]: docsVariantOptionsFor(key)[index] }),
  }
}

// Moving a look slider makes the backdrop "custom"; cycling it picks one of the presets.
const backdropPresets = searchBackdrops.filter((value) => value !== "custom")

// Options that remove the element itself ("off") are left out, so the control never strands you.
const settingControls: Record<string, Control> = {
  ...Object.fromEntries(docsVariantKeys.map((key) => [`docs-${key}`, docsVariant(key)])),
  hero: setting("hero", "Hero", () => heroVariants),
  heroText: setting("heroText", "Hero text", () => heroTextModes),
  heroInstall: setting("heroInstall", "Hero install", () => heroInstalls),
  homeAnnouncement: setting("homeAnnouncement", "Announcement", () => toggles),
  announcementStyle: setting("announcementStyle", "Announcement style", () => announcementStyles),
  bannerLabel: setting("bannerLabel", "Banner label", () => bannerLabels),
  providerLogos: setting("providerLogos", "Provider logos", () => providerLogoStyles),
  subsStyle: setting("subsStyle", "Subscriptions style", () => subsStyles),
  getStartedStyle: setting("getStartedStyle", "Get started style", () => getStartedStyles),
  phoneFeatures: setting("phoneFeatures", "Phone feature list", () => phoneFeatureLists),
  installRowStyle: setting("installRowStyle", "Install row style", () => installRowStyles),
  heroTitleSize: setting("heroTitleSize", "Hero title size", () => heroTitleSizes),
  subtitleWidth: setting("subtitleWidth", "Subtitle width", () => subtitleWidths),
  stickyTitle: setting("stickyTitle", "Sticky title", () => stickyTitles),
  logoWall: setting("logoWall", "Logo row", () => logoRows.filter((row) => row !== "off")),
  logoAnimation: setting("logoAnimation", "Logo animation", () => logoAnimations),
  logoStagger: setting("logoStagger", "Logo stagger ms", () => [70, 100, 120, 160, 200, 250, 300]),
  logoLayout: setting("logoLayout", "Logo layout", () => logoLayouts),
  logoDividers: setting("logoDividers", "Logo dividers", () => toggles),
  // Choosing a label clears a Design mode copy choice for it, so the chosen label shows.
  logoLabel: { ...setting("logoLabel", "Logo label", () => logoLabels), select: selectLogoLabel },
  cardTone: setting("cardTone", "Card colour", () => cardTones),
  cardInfo: setting("cardInfo", "Card info", () => cardInfoLayouts),
  phoneCardContent: setting("phoneCardContent", "Card content", () => phoneCardContents),
  cardVideo: setting("cardVideo", "Card videos", () => cardVideoModes),
  cardHover: setting("cardHover", "Card hover", () => cardHoverModes),
  cardHoverEntry: setting("cardHoverEntry", "Card hover entry", () => cardHoverEntries),
  mobileCover: setting("mobileCover", "Mobile cover", () => mobileCovers),
  productBadges: setting("productBadges", "NEW badges", () => productBadgeModes),
  mobileOrbShade: setting("mobileOrbShade", "Orb shade", () => mobileOrbShades),
  cardLoopSpeed: setting("cardLoopSpeed", "Card loop speed", () => cardVideoSpeeds),
  cardVideoCut: setting("cardVideoCut", "Card video cut", () => cardVideoCuts),
  cardTransition: setting("cardTransition", "Card to page", () => cardTransitions),
  cardGrowDuration: setting("cardGrowDuration", "Grow ms", () => [260, 320, 380, 460, 560, 700]),
  cardShrinkDuration: setting("cardShrinkDuration", "Shrink back ms", () => [80, 100, 110, 130, 150, 180, 220]),
  cardEasing: setting("cardEasing", "Card easing", () => cardEasings),
  extensionsCard: setting("extensionsCard", "Extensions card", () => toggles),
  stats: setting("stats", "Stats", () => statsModes),
  ossProof: setting("ossProof", "Open source proof", () => ossProofs),
  ossVariant: setting("ossVariant", "Open source variant", () => ossVariants),
  avatarAnimation: setting("avatarAnimation", "Avatar animation", () => avatarAnimations),
  avatarLink: setting("avatarLink", "Avatar links", () => avatarLinks),
  avatarStagger: setting("avatarStagger", "Avatar stagger ms", () => [20, 30, 35, 40, 50, 60, 80]),
  toolTiles: setting("toolTiles", "Tool tiles", () => toolTileStyles),
  toolGrid: setting("toolGrid", "Tool grid", () => toolGrids),
  toolsAnimation: setting("toolsAnimation", "Tools animation", () => toolsAnimations),
  toolsStagger: setting("toolsStagger", "Tools stagger ms", () => [30, 45, 60, 80, 100, 140]),
  consoleSection: setting("consoleSection", "Console", () => consoleSections.filter((item) => item !== "off")),
  consoleHeight: setting("consoleHeight", "Console height", () => consoleHeights),
  consoleLabel: setting("consoleLabel", "Console label", () => consoleLabels),
  consoleLayout: setting("consoleLayout", "Console layout", () => consoleLayouts),
  // Page-wide, offered on each home section and the logo row.
  spacer: setting("spacer", "Section spacer", () => spacerStyles),
  spacerLength: setting("spacerLength", "Gradient length", () => [0.5, 0.75, 1, 1.5, 2, 2.5, 3, 4]),
  spacerCount: setting("spacerCount", "Dash count", () => [6, 8, 12, 16, 20, 24, 30, 40]),
  spacerStartDas"#;

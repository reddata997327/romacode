//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/settings.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { isServer } from "solid-js/web"
//   import { createStore, reconcile, unwrap } from "solid-js/store"
//   import { z } from "zod"
//   import { recordHistory, type HistoryChange, type HistoryTarget } from "./history"
//   import { monoFontDefault } from "./mono-fonts"
//   import type { PressIconName } from "./press-icons"
//   import { productPages, type PageSlug } from "./product-data"
//   import docsChoices from "~/lib/docs-choices.json"
//   import defaultSettings from "./settings-defaults.json"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const navVariants: Vec<&str> = vec!["index", "rail"];
pub const logoVariants: Vec<&str> = vec!["wordmark", "icon"];
pub const popoverThemes: Vec<&str> = vec!["auto", "light", "dark"];
pub const statusPreviews: Vec<&str> = vec!["live", "operational", "degraded", "outage", "mixed", "unknown"];
pub const productFeatureColumns: Vec<&str> = vec!["4 columns", "3 columns"];
pub const featureClipStyles: Vec<&str> = vec!["full UI", "focused"];
pub const featureClipCounts: Vec<&str> = vec!["3", "4"];
pub const companionStyles: Vec<&str> = vec!["tiles", "outline", "outline compact", "list"];
pub const logoMenus: Vec<&str> = vec!["cards", "list", "fan"];
pub const logoMenuHovers: Vec<&str> = vec!["grey", "subtle", "blue", "blue fill", "lift"];
pub const logoMenuItems: Vec<&str> = vec!["pill", "card"];
pub const pressIconNames: Vec<&str> = vec!["newspaper", "megaphone", "microphone", "quote", "camera", "folder", "document", "broadcast", "monogram"];
pub const cardTransitions: Vec<&str> = vec!["off", "grow"];
pub const cardEasings: Vec<&str> = vec!["drawer", "expo out", "ease out", "ease in-out", "linear"];
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CardEasingCurvesItem {
    pub drawer: String,
    pub expo_out: String,
    pub ease_out: String,
    pub ease_in_out: String,
    pub linear: String,
}

pub fn cardEasingCurves() -> Vec<CardEasingCurvesItem> {
    vec![
        CardEasingCurvesItem { drawer: "cubic-bezier(0.32, 0.72, 0, 1)", expo_out: "cubic-bezier(0.16, 1, 0.3, 1)", ease_out: "cubic-bezier(0.23, 1, 0.32, 1)", ease_in_out: "cubic-bezier(0.77, 0, 0.175, 1)", linear: "linear" },
    ]
}
pub const linkBlues: Vec<&str> = vec!["console", "classic", "open", "azure", "sky", "ocean", "cobalt", "periwinkle"];
pub const logoScales: Vec<&str> = vec!["current", "28×35", "24×30", "20×25", "16×20"];
pub const menuActives: Vec<&str> = vec!["bar", "brackets", "square", "tint", "text"];
pub const menuColors: Vec<&str> = vec!["grey", "blue"];
pub const buttonHovers: Vec<&str> = vec!["ring", "blue", "blue + ring"];
pub const productButtons: Vec<&str> = vec!["grey", "black"];
pub const pairStyles: Vec<&str> = vec!["steps", "split", "card"];
pub const menuAligns: Vec<&str> = vec!["labels", "edge"];
pub const wideAligns: Vec<&str> = vec!["centred", "left"];
pub const sectionMenuStyles: Vec<&str> = vec!["list", "fan"];
pub const productChevrons: Vec<&str> = vec!["shown", "hidden"];
pub const lightBackgrounds: Vec<&str> = vec!["#fbfbfb", "#fcfcfc", "#fdfdfd", "#fefefe", "#ffffff"];
pub const darkBlues: Vec<&str> = vec!["4f8bff", "6b8fff", "8ea2ff", "7c9dff", "5c8dff", "6aa0ff", "5e9cff"];
pub const cardVideoModes: Vec<&str> = vec!["hover · reverse", "hover · fade", "autoplay"];
pub const cardHoverModes: Vec<&str> = vec!["cut", "fade", "match"];
pub const cardVideoSpeeds: Vec<f64> = vec![1, 1.25, 1.5, 1.75, 2];
pub const cardVideoCuts: Vec<&str> = vec!["cinematic", "angled"];
pub const cardHoverEntries: Vec<&str> = vec!["demo", "continue"];
pub const mobileCovers: Vec<&str> = vec!["orb", "call bar"];
pub const productBadgeModes: Vec<&str> = vec!["show", "hide"];
pub const mobileOrbShades: Vec<f64> = vec![0, 25, 50, 75, 100];
pub const cardTones: Vec<&str> = vec!["color", "mono", "mono + noise"];
pub const cardInfoLayouts: Vec<&str> = vec!["stacked", "inline", "inline compact", "inline + description"];
pub const phoneCardContents: Vec<&str> = vec!["overlay", "below"];
pub const selectionStyles: Vec<&str> = vec!["blue", "muted blue"];
pub const searchStyles: Vec<&str> = vec!["palette", "spotlight", "sheet", "inline", "minimal"];
pub const searchBackdrops: Vec<&str> = vec!["dim", "blur", "none", "custom"];
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SearchBackdropPresetsItem {
    pub dim: String,
    pub blur: String,
    pub none: String,
}

pub fn searchBackdropPresets() -> Vec<SearchBackdropPresetsItem> {
    vec![
        SearchBackdropPresetsItem { dim: "{\"searchBlur\": 0, \"searchDimLight\": 24, \"searchDimDark\": 56}", blur: "{\"searchBlur\": 6, \"searchDimLight\": 8, \"searchDimDark\": 32}", none: "{\"searchBlur\": 0, \"searchDimLight\": 0, \"searchDimDark\": 0}" },
    ]
}
pub const searchTints: Vec<&str> = vec!["neutral", "blue"];
pub const searchMotions: Vec<&str> = vec!["scale", "slide", "none"];
pub const searchResultModes: Vec<&str> = vec!["grouped", "flat"];
pub const searchHints: Vec<&str> = vec!["off", "corner"];
pub const toggles: Vec<&str> = vec!["off", "on"];
pub const voiceOrbModes: Vec<&str> = vec!["always", "off"];
pub const voiceCaptionModes: Vec<&str> = vec!["popover", "top"];
pub const arcadeVersions: Vec<&str> = vec!["image", "3D"];
pub const arcadeModes: Vec<&str> = vec!["hybrid", "image", "3D", "layers"];
pub const arcadeNavBlends: Vec<&str> = vec!["screen", "plus-lighter", "normal"];
pub const arcadeCrts: Vec<&str> = vec!["off", "subtle", "strong"];
pub const arcadeMobileCopies: Vec<&str> = vec!["not available", "game over"];
pub const arcadeLogoReveals: Vec<&str> = vec!["pixels", "column wipe"];
pub const homeSections: Vec<&str> = vec!["products", "logos", "what", "getStarted", "byos", "tools", "openSource", "console"];
pub type HomeSection = String /* (typeof homeSections)[number] */; // original: type HomeSection = (typeof homeSections)[number]
pub fn normalizeHomeOrder(_saved: Vec<String /* readonly string */>) {
    // return normalizeOrder(homeSections, saved)
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NavDefaultsItem {
    pub id: String,
    pub visible: String,
}

pub fn navDefaults() -> Vec<NavDefaultsItem> {
    vec![
        NavDefaultsItem { id: "docs", visible: "true" },
        NavDefaultsItem { id: "products", visible: "true" },
        NavDefaultsItem { id: "data", visible: "true" },
        NavDefaultsItem { id: "console", visible: "true" },
        NavDefaultsItem { id: "models", visible: "true" },
        NavDefaultsItem { id: "subscriptions", visible: "true" },
        NavDefaultsItem { id: "enterprise", visible: "true" },
        NavDefaultsItem { id: "changelog", visible: "false" },
        NavDefaultsItem { id: "github", visible: "false" },
    ]
}
pub type NavItemId = String /* (typeof navDefaults)[number]["id"] */; // original: type NavItemId = (typeof navDefaults)[number]["id"]
pub type NavEntry = String /* { id: string */; // original: type NavEntry = { id: string
// Original TypeScript signature (returns ).
pub fn normalizeNavConfig(_defaults: Vec<String /* readonly { id: string; visible: boolean } */>, _saved: String) {
    // id: string; visible: boolean; label?: string; href?: string; removed?: boolean
}
pub const defaultNavConfig_SOURCE: &str = r#"(): NavEntry[] => navDefaults.map((item) => ({ id: item.id, visible: item.visible }))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const productIds_SOURCE: &str = r#"productPages.map((product) => product.slug)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn normalizeProductsOrder(_saved: Vec<String /* readonly string */>) {
    // return normalizeOrder(productIds, saved)
}
pub const changelogMarkers: Vec<&str> = vec!["active square", "progress"];
pub const changelogTitles: Vec<&str> = vec!["sans", "mono"];
pub const changelogTitleSizes: Vec<&str> = vec!["24 · 500", "26 · 500", "28 · 500", "26 · 600", "18 · 400"];
pub const changelogCarousels: Vec<&str> = vec!["bars", "bars + count", "bars + arrows", "peek", "progress"];
pub const changelogFilters: Vec<&str> = vec!["areas", "all headings"];
pub const themeSwitcherStyles: Vec<&str> = vec!["three buttons", "cycle"];
pub const footerWordmarkAnimations: Vec<&str> = vec!["draw", "hatch only", "off"];
pub const footerWordmarkPlays: Vec<&str> = vec!["drag", "off"];
pub const logoRows: Vec<&str> = vec!["companies", "providers", "off"];
pub const toolTileStyles: Vec<&str> = vec!["icon + name", "logo"];
pub const toolGrids: Vec<&str> = vec!["tiles", "outline"];
pub const logoLayouts: Vec<&str> = vec!["label + 6", "label + 7", "8 logos", "label above + 8", "section"];
pub const logoLabels: Vec<&str> = vec!["Trusted by 22M+ developers", "Trusted by", "Trusted worldwide", "Trusted by users worldwide"];
pub const logoAnimations: Vec<&str> = vec!["fade", "blur", "rise", "flip", "scale", "pixel", "dither", "scanline", "type", "wipe", "glitch"];
pub const avatarAnimations_SOURCE: &str = r#"["same as logos", ...logoAnimations]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const avatarLinks: Vec<&str> = vec!["profile", "commits", "pull requests", "off"];
pub const toolsAnimations_SOURCE: &str = r#"["off", "same as logos", ...logoAnimations]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const logoEasings: Vec<&str> = vec!["ease-out", "ease-in-out", "linear", "snap"];
pub const copyrightMarks: Vec<&str> = vec!["logo", "text"];
pub const brandAssetActionStyles: Vec<&str> = vec!["svg copy", "menu copy", "menu", "split", "icons", "text links", "hover reveal"];
pub const filmPosters: Vec<&str> = vec!["inverted", "light"];
pub const agentButtonCopiedStyles: Vec<&str> = vec!["check only", "copied text"];
pub const strokeDiagrams: Vec<&str> = vec!["off", "highlight", "ruler", "zoom", "tiles", "animated"];
pub const badgeFonts: Vec<&str> = vec!["sans", "mono", "mono caps"];
pub const badgeLayouts: Vec<&str> = vec!["tabs", "rows"];
pub const badgeTabStyles: Vec<&str> = vec!["underline", "plain", "square"];
pub const brandPalettes: Vec<&str> = vec!["blue + clay", "clay + slate"];
pub const variantBackgrounds: Vec<&str> = vec!["mesh", "aurora", "spotlight", "halftone", "isometric", "photo-like", "gradient", "grain", "dither", "grid", "flat"];
pub const pressBoilerplates: Vec<&str> = vec!["long", "long + short"];
pub const legalHubStyles: Vec<&str> = vec!["rows", "cards", "compact list", "grouped", "tiles"];
pub const legalRowHovers: Vec<&str> = vec!["title", "arrow", "grey", "bar", "lift"];
pub const legalHistoryViews: Vec<&str> = vec!["inline", "tabs", "toggle", "contents", "drawer"];
pub const legalPrintStyles: Vec<&str> = vec!["current", "exhibit", "architect", "letterhead", "modular", "swiss"];
pub const architectCovers: Vec<&str> = vec!["c1", "c2", "c3", "c4", "c5"];
pub const architectInteriors: Vec<&str> = vec!["plain", "i1", "i2", "i3", "i4"];
pub const architectRules: Vec<&str> = vec!["solid", "squares", "dashes", "double", "labelled", "dots"];
pub const architectLabelCases: Vec<&str> = vec!["sentence", "upper"];
pub const architectPatterns: Vec<&str> = vec!["grid", "aligned-grid", "lines", "romacode-grid", "molnar-squares", "rotating-ticks", "moire-grids", "phyllotaxis-dots", "concentric-rings", "sine-field", "spiral-lines", "interference", "turning-crosses", "ripple", "unfold", "echoes", "spiral-arms", "pixel-bloom", "fan", "warped-grid", "shockwave"];
pub const legalSummaryStyles: Vec<&str> = vec!["box", "rule", "plain", "callout", "columns", "accordion"];
pub const pressCompanyStyles: Vec<&str> = vec!["grid", "list"];
pub const pressContactStyles: Vec<&str> = vec!["rows", "cards"];
pub const pressCopyStyles: Vec<&str> = vec!["label", "link", "icon", "click", "button"];
pub const pressMediaLayouts: Vec<&str> = vec!["products", "strip", "thumbnails", "filmstrip", "grid", "wall", "fan"];
pub const footerLayouts: Vec<&str> = vec!["list", "columns"];
pub const footerLinkSets: Vec<&str> = vec!["community", "classic"];
pub const statusBarCounts: Vec<&str> = vec!["3", "4", "5", "6"];
pub const navGroups: Vec<&str> = vec!["flat", "grouped"];
pub const navNumbers: Vec<&str> = vec!["01", "1"];
pub const bodyWeights: Vec<&str> = vec!["400", "450", "500"];
pub const sidebarWidths: Vec<&str> = vec!["fixed", "fifth column"];
pub const sectionWidths: Vec<&str> = vec!["3 columns", "4 columns"];
pub const sectionColumns: Vec<&str> = vec!["2 columns", "3 columns"];
pub const spacerStyles: Vec<&str> = vec!["space", "line", "dashed", "hatch", "dot gradient", "dither gradient"];
pub const ditherOrientations: Vec<&str> = vec!["vertical", "horizontal"];
pub const ditherDirections: Vec<&str> = vec!["down", "up", "centre", "left to right", "right to left"];
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DitherDirectionsForItem {
    pub vertical: String,
    pub horizontal: String,
}

pub fn ditherDirectionsFor() -> Vec<DitherDirectionsForItem> {
    vec![
        DitherDirectionsForItem { vertical: "[\"down\", \"up\", \"centre\"]", horizontal: "[\"left to right\", \"right to left\", \"centre\"]" },
    ]
}
pub const ditherLengths: Vec<&str> = vec!["0.5 columns", "0.75 columns", "1 column", "1.5 columns", "2 columns", "2.5 columns", "3 columns", "4 columns", "full width"];
pub const ditherPatterns: Vec<&str> = vec!["bayer 2×2", "bayer 4×4", "bayer 8×8", "noise"];
pub const heroVariants: Vec<&str> = vec!["current", "two-up", "three-up", "full"];
pub const subtitleWidths: Vec<&str> = vec!["2 columns", "3 columns", "4 columns"];
pub const heroTitleSizes: Vec<&str> = vec!["64px", "fitted"];
pub const stickyTitles: Vec<&str> = vec!["off", "shrink", "shrink frosted"];
pub const heroTextModes: Vec<&str> = vec!["static", "roll", "flap"];
pub const announcementStyles: Vec<&str> = vec!["text", "chip", "bar", "banner"];
pub const bannerLabels: Vec<&str> = vec!["badge", "plain"];
pub const providerLogoStyles: Vec<&str> = vec!["none", "row", "inline", "grid", "marquee"];
pub const subsStyles: Vec<&str> = vec!["grid", "split", "tabs", "A rows", "B wall", "C names"];
pub const getStartedStyles: Vec<&str> = vec!["steps", "ladder", "sentence", "terminal", "cards"];
pub const phoneFeatureLists: Vec<&str> = vec!["accordion", "highlights + list", "show more", "highlights", "swipe deck"];
pub const heroInstalls: Vec<&str> = vec!["off", "line", "tabs", "above carousel", "agent only"];
pub const installRowStyles: Vec<&str> = vec!["inline", "text link right", "text link left", "icon only", "two rows", "ghost button left", "segmented", "button"];
pub const statsModes: Vec<&str> = vec!["slot", "odometer", "rolling"];
pub const ossProofs: Vec<&str> = vec!["stats", "section", "off"];
pub const ossVariants: Vec<&str> = vec!["current", "fork"];
pub const consoleSections: Vec<&str> = vec!["section", "panel", "inline", "slim", "split", "corner", "off"];
pub const consoleHeights: Vec<&str> = vec!["auto", "card", "half", "compact"];
pub const consoleLabels: Vec<&str> = vec!["inside", "left"];
pub const consoleLayouts: Vec<&str> = vec!["block", "columns", "standard"];
pub const cornerButtons: Vec<&str> = vec!["neutral", "outline", "link", "primary"];
pub const docsSwitchers: Vec<&str> = vec!["lockup", "topbar", "list", "tabs", "dropdown"];
pub const docsSubmenus: Vec<&str> = vec!["flyout", "nested"];
pub const docsNavs: Vec<&str> = vec!["combined", "split"];
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DocsVariantComponentsItem {
    pub typography: String,
    pub lists: String,
    pub blockquote: String,
    pub callout: String,
    pub tabs: String,
    pub code: String,
    pub codeTitle: String,
    pub codeLines: String,
    pub codeDiff: String,
    pub terminal: String,
    pub fileTree: String,
    pub steps: String,
    pub cards: String,
    pub tables: String,
    pub badges: String,
    pub details: String,
    pub media: String,
    pub api: String,
    pub config: String,
    pub cli: String,
    pub pagination: String,
    pub contents: String,
    pub breadcrumbs: String,
    pub search: String,
    pub switchers: String,
    pub editLink: String,
    pub feedback: String,
    pub kbd: String,
    pub inlineCode: String,
}

pub fn docsVariantComponents() -> Vec<DocsVariantComponentsItem> {
    vec![
        DocsVariantComponentsItem { typography: "Typography", lists: "Lists", blockquote: "Blockquote", callout: "Callout", tabs: "Tabs", code: "Code block", codeTitle: "Titled code", codeLines: "Line numbers", codeDiff: "Diff", terminal: "Terminal", fileTree: "File tree", steps: "Steps", cards: "Cards", tables: "Tables", badges: "Badges", details: "Details", media: "Images and video", api: "API reference", config: "Config reference", cli: "CLI reference", pagination: "Prev / next", contents: "Contents rail", breadcrumbs: "Breadcrumbs", search: "Search box", switchers: "Switchers", editLink: "Edit on GitHub", feedback: "Feedback", kbd: "Keys", inlineCode: "Inline code" },
    ]
}
pub type DocsVariantKey = String /* keyof typeof docsVariantComponents */; // original: type DocsVariantKey = keyof typeof docsVariantComponents
pub const docsVariantKeys_SOURCE: &str = r#"Object.keys(docsVariantComponents) as DocsVariantKey[]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const docsVariantOptions: Vec<&str> = vec!["1", "2", "3", "4", "5", "6", "7", "8", "9"];
pub type DocsVariantOption = String /* (typeof docsVariantOptions)[number] */; // original: type DocsVariantOption = (typeof docsVariantOptions)[number]
pub const docsVariantSquare: Vec<&str> = vec!["tabs", "code", "codeTitle", "codeLines", "codeDiff", "terminal", "fileTree", "api", "config", "cli", "inlineCode"];
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DocsVariantProposedItem {
    pub cards: String,
    pub badges: String,
    pub pagination: String,
    pub contents: String,
    pub kbd: String,
}

pub fn docsVariantProposed() -> Vec<DocsVariantProposedItem> {
    vec![
        DocsVariantProposedItem { cards: "6", badges: "6", pagination: "6", contents: "6", kbd: "6" },
    ]
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DocsVariantNewItem {
    pub fileTree: String,
}

pub fn docsVariantNew() -> Vec<DocsVariantNewItem> {
    vec![
        DocsVariantNewItem { fileTree: "[\"7\", \"8\", \"9\"]" },
    ]
}
pub const docsVariantOptionsFor_SOURCE: &str = r#"(key: DocsVariantKey) => docsVariantOptions.slice(0, docsVariantCount[key] ?? 5)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const docsVariantOptionName_SOURCE: &str = r#"(key: DocsVariantKey, value: DocsVariantOption) => {
  if (key === "typography" && value === "6") return "Site scale"
  if (key === "api" && value === "7") return "Endpoint card"
  if (key === "fileTree" && value === "7") return "Indent only"
  if (key === "fileTree" && value === "8") return "Guide lines"
  if (key === "fileTree" && value === "9") return "Plain code block"
  if (value === "6" && docsVariantSquare.includes(key)) return "Vercel square"
  if (value === docsVariantProposed[key]) return "Proposed"
  return undefined
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const docsVariantRecommended_SOURCE: &str = r#"parseDocsChoices(docsChoices)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn parseDocsChoices(_value: String) {
    // if (typeof value !== "object" || value === null) return {}
    //   return Object.fromEntries(
    //     Object.entries(value).filter(
    //       (entry): entry is [DocsVariantKey, DocsVariantOption] =>
    //         docsVariantKeys.some((key) => key === entry[0]) &&
    //         docsVariantOptionsFor(entry[0] as DocsVariantKey).some((option) => option === entry[1]),
    //     ),
    //   ) as Partial<Record<DocsVariantKey, DocsVariantOption>>
}
pub const docsVersionNotices: Vec<&str> = vec!["frosted top", "boxed", "spaced", "hairline", "frosted", "inverted", "blue", "inline", "docked"];
pub const terminalInstalls: Vec<&str> = vec!["button", "exposed"];
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CarouselBreakpointsItem {
    pub key: String,
    pub label: String,
    pub min: String,
}

pub fn carouselBreakpoints() -> Vec<CarouselBreakpointsItem> {
    vec![
        CarouselBreakpointsItem { key: "xl", label: "≥ 1600px", min: 1600 },
        CarouselBreakpointsItem { key: "lg", label: "1280–1599px", min: 1280 },
        CarouselBreakpointsItem { key: "md", label: "960–1279px", min: 960 },
        CarouselBreakpointsItem { key: "sm", label: "640–959px", min: 640 },
        CarouselBreakpointsItem { key: "xs", label: "< 640px", min: 0 },
    ]
}
pub type CarouselConfig = String /* Record<(typeof carouselBreakpoints)[number]["key"], number> */; // original: type CarouselConfig = Record<(typeof carouselBreakpoints)[number]["key"], number>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CarouselPresetsItem {
    pub default: String,
    pub four_across: String,
    pub all_four: String,
    pub roomy: String,
    pub dense: String,
}

pub fn carouselPresets() -> Vec<CarouselPresetsItem> {
    vec![
        CarouselPresetsItem { default: "{\"xl\": 4, \"lg\": 4, \"md\": 2.5, \"sm\": 2.2, \"xs\": 1.1}", four_across: "{\"xl\": 4, \"lg\": 3.5, \"md\": 2.5, \"sm\": 2.5, \"xs\": 1.15}", all_four: "{\"xl\": 4, \"lg\": 4, \"md\": 3.5, \"sm\": 2.5, \"xs\": 1.25}", roomy: "{\"xl\": 3, \"lg\": 2.5, \"md\": 2, \"sm\": 1.5, \"xs\": 1.1}", dense: "{\"xl\": 4.5, \"lg\": 4, \"md\": 3, \"sm\": 2, \"xs\": 1.25}" },
    ]
}
pub const carouselPresetNames: Vec<&str> = vec!["custom"];
pub type SiteSettings = String /* z.infer<ReturnType<typeof createSchema>> */; // original: type SiteSettings = z.infer<ReturnType<typeof createSchema>>
pub fn siteSettingsSchema() {
    // return (schema ??= createSchema())
}
pub const siteSettingsDefaults_SOURCE: &str = r#"import.meta.env.PROD
  ? (defaultSettings as SiteSettings)
  : siteSettingsSchema().parse({})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn loadSiteSettings() {
    // loaded = true
    //   if (!import.meta.env.DEV) return
    //   const raw = localStorage.getItem(key)
    //   if (!raw) return
    //   const migrated = migrateSettings(parseJson(raw))
    //   // Saves the migration, so a cut picked after it isn't migrated again on the next load.
    //   if (typeof migrated === "object" && migrated !== null && JSON.stringify(migrated) !== raw)
    //     localStorage.setItem(key, JSON.stringify(migrated))
    //   const parsed = siteSettingsSchema().safeParse(migrated)
    //   if (!parsed.success) return
    //   // Hydration keeps the server's attribute values while the bindings remember the values they saw,
    //   // so a setting that was already loaded before hydration never reaches the DOM. Pass through the
    //   // defaults, let the bindings run, then apply the saved values in a microtask (before paint).
    //   const saved = withPreset(parsed.data)
    //   setStore(reconcile(structuredClone(defaults)))
    //   queueMicrotask(() => {
    //     setStore(reconcile(saved))
    //     recorded = structuredClone(unwrap(siteSettings))
    //   })
}
pub fn spacerGradientRule(_s: String /* Pick<SiteSettings */, __spacerLength_____spacerCount_____spacerStartDash_____spacerStartGap_____spacerCurve__: String, _prefix: String) {
    // const count = Math.max(1, Math.round(s.spacerCount))
    //   const eases = Array.from({ length: count }, (_, index) => (count > 1 ? index / (count - 1) : 1) ** s.spacerCurve)
    //   const total = eases.reduce((sum, ease) => sum + ease, 0) || 1
    //   const gaps = eases.reduce((sum, ease) => sum + s.spacerStartGap * (1 - ease), 0)
    //   // A dash is the start dash plus its share of what the dashes and gaps leave of the length.
    //   const fixed = (gaps + count * s.spacerStartDash) / total
    //   const edges = eases.reduce<{ px: number; share: number; stops: [number, number][] }>(
    //     (acc, ease) => {
    //       const dash = { px: acc.px + s.spacerStartDash - ease * fixed, share: acc.share + ease / total }
    //       const gap = { px: dash.px + s.spacerStartGap * (1 - ease), share: dash.share }
    //       return { ...gap, stops: [...acc.stops, [dash.px, dash.share], [gap.px, gap.share]] }
    //     },
    //     { px: 0, share: 0, stops: [] },
    //   ).stops
    //   const length = `min(100%, var(--spacer-label) * ${s.spacerLength})`
    //   const stops = edges.map(
    //     ([px, share], index) =>
    //       `${index % 2 ? "transparent" : "var(--border)"} 0 round(calc(${px.toFixed(3)}px + ${length} * ${share.toFixed(5)}), 1px)`,
    //   )
    //   return `@supports (width: round(1%, 1px)) { ${prefix}[data-site][data-spacer="dot gradient"] :is([data-component="block"], [data-component="logo-wall"]:not([data-layout="section"])) { background-image: linear-gradient(to right, ${stops.join(", ")}, var(--border) 0); } }`
}
pub fn ditherGradientRule(_s__Pick______SiteSettings: String, ____ditherHeight_________ditherOrientation_________ditherDirection_________ditherLength_________ditherPixel_________ditherPattern_________ditherDensity_________ditherOpacity_________ditherCurve_________ditherLine_____: String, _prefix: String) {
    // const pixel = s.ditherPixel
    //   const height = s.ditherHeight
    //   const size =
    //     s.ditherPattern === "bayer 2×2" ? 2 : s.ditherPattern === "bayer 8×8" ? 8 : s.ditherPattern === "noise" ? 16 : 4
    //   // Bayer matrices double from [[0]]: each quadrant is 4 × the smaller matrix plus 0, 2, 3 or 1.
    //   const bayer = Array.from({ length: Math.log2(size) }).reduce<number[][]>(
    //     (matrix) =>
    //       Array.from({ length: matrix.length * 2 }, (_, y) =>
    //         Array.from(
    //           { length: matrix.length * 2 },
    //           (_, x) =>
    //             4 * matrix[y % matrix.length][x % matrix.length] +
    //             [
    //               [0, 2],
    //               [3, 1],
    //             ][Math.floor(y / matrix.length)][Math.floor(x / matrix.length)],
    //         ),
    //       ),
    //     [[0]],
    //   )
    //   const threshold = (x: number, y: number) => {
    //     if (s.ditherPattern !== "noise") return (bayer[y % size][x % size] + 0.5) / (size * size)
    //     const value = Math.sin((x % size) * 12.9898 + (y % size) * 78.233) * 43758.5453
    //     return value - Math.floor(value)
    //   }
    //   const horizontal = s.ditherOrientation === "horizontal"
    //   // A direction left over from the other orientation falls back to that orientation's first one.
    //   const direction = horizontal
    //     ? ["left to right", "right to left", "centre"].includes(s.ditherDirection)
    //       ? s.ditherDirection
    //       : "left to right"
    //     : ["down", "up", "centre"].includes(s.ditherDirection)
    //       ? s.ditherDirection
    //       : "down"
    //   // How dense the fade is at `at` (0 to 1 along it): full at the dense end, eased off by the curve.
    //   const strength = (at: number) => {
    //     const near =
    //       direction === "up" || direction === "right to left"
    //         ? at
    //         : direction === "centre"
    //           ? 1 - Math.abs(at * 2 - 1)
    //           : 1 - at
    //     return (s.ditherDensity / 100) * near ** s.ditherCurve
    //   }
    //   // Dots on in a `columns` × `rows` grid, as one path with each row's neighbours merged into runs.
    //   const dots = (columns: number, rows: number, on: (x: number, y: number) => boolean) =>
    //     Array.from({ length: rows }, (_, y) =>
    //       Array.from({ length: columns }, (_, x) => on(x, y))
    //         .reduce<[number, number][]>((runs, lit, x) => {
    //           if (!lit) return runs
    //           const last = runs[runs.length - 1]
    //           if (last && last[0] + last[1] === x) return [...runs.slice(0, -1), [last[0], last[1] + 1]]
    //           return [...runs, [x, 1]]
    //         }, [])
    //         .map(([x, length]) => `M${x} ${y}h${length}v1h-${length}z`)
    //         .join(""),
    //     ).join("")
    //   const sel = `${prefix}[data-site][data-spacer="dither gradient"] :is([data-component="block"], [data-component="logo-wall"]:not([data-layout="section"]))`
    //   const span =
    //     s.ditherLength === "full width" ? "100%" : `min(100%, var(--spacer-label) * ${parseFloat(s.ditherLength)})`
    // // ... (truncated 38 lines)
}
pub fn migrateSettings(_saved: String, _recommended___docsVariantRecommended: String) {
    // if (typeof saved !== "object" || saved === null) return saved
    //   // Angled became the default card cut (Nov 3 2026): settings saved before that switch to it once
}
pub fn setSiteSetting(_name: K, _value: String /* SiteSettings[K] */) {
    // setStore(name, value as never)
    //   save([name])
}
pub fn setLogoTuning(_style: S, _name: K, _value: String /* SiteSettings["logoTuning"][S][K] */) {
    // setStore("logoTuning", style, name as never, value as never)
    //   save(["logoTuning"])
}
pub fn parseSiteSettings(_raw: String) {
    // if (typeof raw !== "object" || raw === null || Array.isArray(raw)) return undefined
    //   if (!Object.keys(raw).some((name) => name in defaults)) return undefined
    //   const parsed = siteSettingsSchema().safeParse(migrateSettings(raw))
    //   if (!parsed.success) return undefined
    //   return withPreset(parsed.data)
}
pub fn importSiteSettings(_raw: String) {
    // const parsed = parseSiteSettings(raw)
    //   if (!parsed) return false
    //   setStore(reconcile(parsed))
    //   recordHistory(settingsHistory, changesSince(settingNames()), { label: "Import settings" })
    //   recorded = structuredClone(unwrap(siteSettings))
    //   localStorage.setItem(key, JSON.stringify(siteSettings))
    //   return true
}
pub fn resetSiteSettings() {
    // const versions = structuredClone(unwrap(siteSettings.navVersions))
    //   setStore(reconcile({ ...structuredClone(defaults), navVersions: versions }))
    //   recordHistory(settingsHistory, changesSince(settingNames()), { label: "Reset all" })
    //   recorded = structuredClone(unwrap(siteSettings))
    //   localStorage.removeItem(key)
    //   if (versions.length > 0) write(["navVersions"])
}
pub fn labelSiteSettings(_labels: String /* Partial<Record<keyof SiteSettings */, _string__: String) {
    // Object.assign(settingLabels, labels)
}
pub fn setCarouselSetting(_name: String /* keyof CarouselConfig */, _value: f64) {
    // setStore("carousel", name, value)
    //   setStore("carouselPreset", "custom")
    //   save(["carousel", "carouselPreset"])
}
pub fn setSectionWidth(_name: String /* keyof CarouselConfig */, _value: String /* (typeof sectionWidths)[number] */) {
    // setStore("sectionWidth", name, value)
    //   save(["sectionWidth"])
}
pub fn setDitherOrientation(_value: String /* (typeof ditherOrientations)[number] */) {
    // const directions: readonly string[] = ditherDirectionsFor[value]
    //   setStore("ditherOrientation", value)
    //   if (!directions.includes(siteSettings.ditherDirection)) setStore("ditherDirection", ditherDirectionsFor[value][0])
    //   save(["ditherOrientation", "ditherDirection"])
}
pub fn setSearchBackdrop(_value: String /* (typeof searchBackdrops)[number] */) {
    // if (value !== "custom") setStore(searchBackdropPresets[value])
    //   setStore("searchBackdrop", value)
    //   save(searchLookKeys)
}
pub fn setSearchLook(_typeof_searchLookKeys: String) {
    // setStore(name, value as never)
    //   if (name in searchBackdropPresets.dim) setStore("searchBackdrop", "custom")
    //   save([name, "searchBackdrop"])
}
pub fn resetSearchLook() {
    // setStore(Object.fromEntries(searchLookKeys.map((name) => [name, defaults[name]])))
    //   save(searchLookKeys, "Reset search look")
}
pub fn applyCarouselPreset(_name: String /* (typeof carouselPresetNames)[number] */) {
    // if (name !== "custom") setStore("carousel", reconcile({ ...carouselPresets[name] }))
    //   setStore("carouselPreset", name)
    //   save(["carousel", "carouselPreset"])
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The feature list under the clips on product pages: four card columns (4 + 2) or three (3 + 3).
// How many clips the product page showcase shows: three, or four on the four card columns.
// "More open source products": grey tiles, one ruled grid of hairlines (with full or one-line
// cells), or a ruled list with one app per row.
// The logo's right-click menu: a plain list, preview cards that spring open, or previews with
// labels that fan out down from the logo like a Dock stack.
// How a logo menu item shows hover and keyboard focus: the shared menu grey (light grey tint and a
// mid-grey bar on the left), the original quiet change, a blue outline and tint (the default), a
// stronger blue fill with a blue label, or a small nudge right with a lifted shadow.
// A fan item: the preview with its label in a pill beside it, or one compact card holding both.
// The icon on the logo fan's Press item (press-icons.ts draws them).
// Clicking a carousel card: change page as usual, or grow the card into the product page hero.
// The curve the card and hero box moves on. "drawer" is a fast start that settles slowly.
// The link and accent blue (Settings › Link blue). "console" (the default) is the Console accent;
// "classic" is the old browser blue.
// The Console blue's dark-mode partner (Settings › Dark blue), by hex.
// The logo mark's size inside its fixed box (the box stays lined up with the nav's brackets).
// "current" fills the box (28.89 × 36.11 beside the nav); the others are whole-pixel 4:5 sizes.
// Shared with the product nav demos (public/nav-demo/switcher.js reads it from localStorage).
// How menus mark the current item (the language picker, the docs lockup and the product switcher in
// public/nav-demo/switcher.js, which reads it from localStorage). Compared side by side in the
// active-item mock (romacode/active-item, port 3279).
// "check" is gone: a saved "check" falls back to the bar.
// The menus' hover tint and hover bar: grey (a light grey tint and a mid-grey bar, keyboard focus
// the same) or the link blue (the default). Shared with public/nav-demo/switcher.js, which reads
// it from localStorage.
// How buttons answer hover: a blue ring, a blue fill, or both.
// The product pages' and /product' action buttons: the neutral grey button, or the dark one.
// The Mobile page's "Connect your phone": numbered steps, an explanation beside what you'll see, or a callout card.
// Where the nav dropdowns (docs lockup, product switcher) start: shifted left so the item labels
// start at the trigger's text, or with the menu's own edge at the trigger's text.
// Windows wider than the layout (1728px, site.css): the sidebar and content centred as one group,
// with the corner controls at its corners, or kept at the left edge with them at the window's.
// The style of the section menus that open from the top-bar chevrons (the Docs lockup and the Data
// and Console product switchers in public/nav-demo/switcher.js, which reads it from localStorage):
// the list pop-up, or a fan of cards that spring out one after another like the logo's fan menu.
// The chevron after the product name in the Data and Console navs (public/nav-demo/switcher.js,
// which reads it from localStorage). Hidden leaves out the switcher menu too, so the name is a plain
// link to the product's home. The Docs lockup keeps its chevron either way.
// The light theme's page background, from off-white (#fbfbfb, the default) to pure white.
// How a carousel card hands over from its resting loop to the hover video: an instant cut to the
// video from its start, a plain crossfade, or the short swap tuned for hover videos that start on
// the loop's framing.
// Playback speed of the cards' short resting loops. (The hover videos are cut to hold each shot for
// its length, so they always play at 1×.)
// The card hover video: "cinematic", straight-on locked-off shots joined by hard cuts
// (card-hover/cinematic), or "angled", the same story with the UI on a 3D plane and each shot held
// at its own camera angle (card-hover/angled, made by product-videos/cinematic/angle.py), the
// default. Saved values from older builds ("original", "snappy": panning cuts, now archived) fall
// back to "angled".
// What hovering a carousel card shows: "demo" stops the loop and switches to the product demo (a cut
// of the hover video that starts on the product UI); "continue" plays the hover video from the
// loop's framing, so the loop seems to open out into the product.
// The Mobile card's animated cover: Romacode Mobile's Living Orb in a call, in neutral greys
// (card-loops/mobile-orb-<shade>, rendered from voice/wisp-orb.ts), or the earlier loop of the call
// bar (card-loops/mobile). Each shade, the strength of the sphere shading over the lens, is its own
// rendered loop: 0 is the WispOrb lens as it is.
// The "NEW" badge on product cards (home carousel and /product): only Mobile carries one.
// Carousel media at rest: full colour, monochrome, or monochrome with film grain. Hover brings the colour back.
// The carousel card's text under the media: title, description and button stacked, or the title
// and button on one row (with a smaller secondary button, or with the description under the row).
// On phones and tablets, the home carousel card's title, description and button: over the bottom of the media on
// a dark gradient, so the card is only as tall as its media, or under the media as on wider screens.
// The ⌘K site search (search.tsx): a centred command palette, a large Spotlight-style input, a
// right-hand sheet, a panel dropping from the top edge under the nav, or an input with compact rows.
// The backdrop is a preset of the look sliders below; moving a backdrop slider makes it "custom".
// Backdrop blur in px and the overlay's opacity in percent, in light and dark mode.
// The overlay's colour: black, or a dark tint of the link blue.
// The search has no visible trigger; "corner" adds a small ⌘K hint in the bottom-right"#;

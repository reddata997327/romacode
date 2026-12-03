//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/site-banner-script.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createSignal } from "solid-js"
//   import { announcementCopy, announcements } from "./announcement"
//   import { designCopy } from "./design-copy"
//   import { siteSettings } from "./settings"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const dismissKey: &str = "romacode-announcement-dismissed";
pub const bannerDismissScript_SOURCE: &str = r#"`(()=>{try{const r=document.currentScript.parentElement"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const message_SOURCE: &str = r#"() => designCopy("home.announcement", announcementCopy(announcements[0]))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const bannerVisible_SOURCE: &str = r#"() =>
  siteSettings.homeAnnouncement === "on" && siteSettings.announcementStyle === "banner" && dismissed() !== message()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const bannerTopColor_SOURCE: &str = r#"() => (bannerVisible() && onTop() ? blue() : undefined)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const bannerThemeColorScript_SOURCE: &str = r#"`(()=>{const a=document.currentScript.parentElement"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The banner's message as it was dismissed with ×, kept apart from the Announcement setting so a
// new message shows again. Read after hydration; bannerDismissScript applies it before first paint.
// The message the banner will show as a script expression: Design mode's choice, as designCopy picks
// it, on the development server (its options for "home.announcement" are the announcements), and the
// page's own message in production, which has no Design mode.
const own = JSON.stringify(announcementCopy(announcements[0]))
const shown = import.meta.env.DEV
  ? `(()=>{const c=JSON.parse(localStorage.getItem("romacode-site-design-copy-v2")||"null")||{};const id="home.announcement";const i=(c.choice&&c.choice[id])||0;const o=${JSON.stringify(announcements.map(announcementCopy))}.concat((c.custom&&c.custom[id])||[]);return i===0?${own}:o[i-1]||${own}})()`
  : own

/**
 * Runs while the page is parsed, after the settings script has set data-banner: drops it again when
 * the message the banner will show was dismissed.
 */
if(!r.hasAttribute("data-banner"))return;const d=localStorage.getItem(${JSON.stringify(dismissKey)});if(!d)return;const m=${shown};if(d===m)r.removeAttribute("data-banner")}catch{}})()`

// The banner's state, which the page reads too (site.tsx) without loading the banner itself.
export const [dismissed, setDismissed] = createSignal<string>()

/** On when the announcement is on in the "banner" style (the other styles are home only) and its message wasn't dismissed. */
// Whether the banner still covers the top of the screen (it scrolls away with the page), and its blue
// as painted, which follows the theme and the blue settings.
export const [onTop, setOnTop] = createSignal(true)
export const [blue, setBlue] = createSignal<string>()

/**
 * The banner's blue while it is open and covers the top of the screen, else undefined: the browser
 * bar colour (theme-color) then matches it, so the status bar area and the banner read as one surface.
 */
/**
 * Runs while the page is parsed, right after the banner: when it is open, gives the theme-color tags
 * its blue before first paint. The stylesheets come before it in the document, so it reads the blue
 * as painted; it skips the tags if they have not applied yet.
 */
if(!a.hasAttribute("data-banner"))return;const l=a.querySelector('[data-component="announcement-banner"] a');const c=l&&getComputedStyle(l).backgroundColor;if(!c||c==="transparent"||/, 0\\)$/.test(c))return;document.querySelectorAll('meta[name="theme-color"]').forEach((m)=>{m.content=c})})()`"#;

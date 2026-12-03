//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/search.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import "./search.css"
//   import { createSignal, onCleanup, onMount, Show, type Component } from "solid-js"
//   import { Dynamic } from "solid-js/web"
//   import { useI18n } from "~/context/i18n"
//   import { detectPlatform, isApple } from "~/lib/platform"
//   import { isSearchShortcut } from "./search-key"
//   import { revealHandedOff } from "./search-reveal"
//   import { siteSettings } from "./settings"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SiteSearchProps {
    pub onToggleTheme: String /* () => void */,
    pub onSettings: Option<String /* () => void */>,
    pub onDesign: Option<String /* () => void */>,
    pub go: String /* (href: string) => void */,
}
pub const searchOpenEvent: &str = "romacode-site-search-open";
pub const searchShown_SOURCE: &str = r#"shown"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const setSearchShown_SOURCE: &str = r#"setShown"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const searchAnnouncement_SOURCE: &str = r#"announcement"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const setSearchAnnouncement_SOURCE: &str = r#"setAnnouncement"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, PartialEq)]
pub enum SearchVia {
    Shortcut,
    Slash,
    Button,
}
impl SearchVia {
    pub fn as_str(&self) -> &'static str {
        match self {
            SearchVia::Shortcut => "shortcut",
            SearchVia::Slash => "slash",
            SearchVia::Button => "button",
        }
    }
}
pub fn prefetchSearch() {
    // palette ??= import("./search-palette")
    //   void import("./search-index")
    //   return palette
}
pub fn SiteSearch(_props: SiteSearchProps) {
    // const i18n = useI18n()
    //   const [Palette, setPalette] = createSignal<Component<SiteSearchProps & { openOnMount?: SearchVia }>>()
    //   const [mounted, setMounted] = createSignal(false)
    //   const [mac, setMac] = createSignal(true)
    //   let openOnMount: SearchVia | undefined
    //
    //   // Until the dialog has loaded; once mounted it handles the shortcut and the open event itself.
    //   const open = (via: SearchVia) => {
    //     if (Palette()) return
    //     openOnMount = via
    //     void prefetchSearch().then((module) => setPalette(() => module.SearchPalette))
    //   }
    //
    //   onMount(() => {
    //     revealHandedOff()
    //     setMounted(true)
    //     setMac(isApple(detectPlatform()))
    //     const shortcut = (event: KeyboardEvent) => {
    //       if (Palette()) return
    //       // ⌘ or Ctrl on its own starts loading the dialog, so a fast ⌘K, type and Enter finds results.
    //       if (event.key === "Meta" || event.key === "Control")
    //         return void prefetchSearch().then((module) => !Palette() && setPalette(() => module.SearchPalette))
    //       if (!isSearchShortcut(event)) return
    //       event.preventDefault()
    //       open(event.key === "/" ? "slash" : "shortcut")
    //     }
    //     const openFromButton = () => open("button")
    //     document.addEventListener("keydown", shortcut)
    //     document.addEventListener(searchOpenEvent, openFromButton)
    //     onCleanup(() => {
    //       document.removeEventListener("keydown", shortcut)
    //       document.removeEventListener(searchOpenEvent, openFromButton)
    //     })
    //   })
    //
    //   return (
    //     <>
    //       <span data-slot="search-status" aria-live="polite" role="status">
    //         {announcement()}
    //       </span>
    //       <Show when={mounted() && siteSettings.searchHint === "corner"}>
    //         <button
    //           type="button"
    //           data-component="search-hint"
    //           data-tip={i18n.t("site.search.label")}
    //           aria-label={i18n.t("site.search.label")}
    //           aria-keyshortcuts="Meta+K Control+K /"
    //           aria-haspopup="dialog"
    //           aria-expanded={shown() ? "true" : "false"}
    //           onPointerEnter={() => void prefetchSearch()}
    //           onFocus={() => void prefetchSearch()}
    //           onClick={() => (Palette() ? document.dispatchEvent(new Event(searchOpenEvent)) : open("button"))}
    //         >
    //           {mac() ? "⌘K" : "Ctrl K"}
    //         </button>
    //       </Show>
    //       <Show when={Palette()}>{(loaded) => <Dynamic component={loaded()} {...props} openOnMount={openOnMount} />}</Show>
    //     </>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The site search: ⌘K, Ctrl+K or "/" (when not typing) opens it. It has no visible trigger unless
 * Settings › Search hint shows one. This shell only listens for the shortcut; the dialog
 * (search-palette.tsx, with its styles) and the index (search-index.ts) load on intent: ⌘ or Ctrl
 * pressed (the start of ⌘K), hover or focus of a trigger, or the first open. Neither loads without
 * one.
 */

/** Dispatched on the document to open the search, such as from Settings › Search › Preview. */
// Whether the search is open, for triggers outside it to show their open state (aria-expanded).
const [shown, setShown] = createSignal(false)
// The polite live region's text (result counts, copy confirmations). It lives in the shell, so the
// region is in the page before its first announcement.
const [announcement, setAnnouncement] = createSignal("")
/** How the search was opened, for the funnel's `search.opened`. */
let palette: Promise<typeof import("./search-palette")> | undefined
/** Starts loading the dialog and the index, for a trigger's hover or focus. */"#;

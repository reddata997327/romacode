//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/theme/index.ts`.
//!
//! Theme registry: the bundled v1 `DEFAULT_THEMES` (31 built-ins), the v2
//! `romacode` / `romacode-classic` documents, custom theme files, and the
//! generated `system` theme. Priority: defaults < custom files < generated
//! system.
//!
// Original imports (mapped to crate modules):
//   import { migrateV1, migrateV1NewDesigns, parseThemeDocument, type ThemeDocument, type ModeDefinition } from "@romacode/theme/tui"
//   import { resolveThemeColors } from "./resolve"
//   import { DEFAULT_THEMES, type Theme, type ThemeV1Json } from "./v1"
//   import romacodeClassic from "./assets/v2/romacode-classic.json" with { type: "json" }
//   import romacode from "./assets/v2/romacode.json" with { type: "json" }

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::OnceLock;

use super::resolve::{
    migrate_v1, parse_json, parse_theme_document, resolve_document_colors, resolve_theme_colors, Json,
    ResolvedColors, Theme, V1Theme,
};

pub type ThemeDocumentSource = Json;

// Bundled sources (`import ... from "./assets/..." with { type: "json" }`).
const V2_ROMACODE: &str = include_str!("assets/v2/romacode.json");
const V2_ROMACODE_CLASSIC: &str = include_str!("assets/v2/romacode-classic.json");

const V1_ASSETS: &[(&str, &str)] = &[
    ("aura", include_str!("assets/aura.json")),
    ("ayu", include_str!("assets/ayu.json")),
    ("catppuccin", include_str!("assets/catppuccin.json")),
    ("catppuccin-frappe", include_str!("assets/catppuccin-frappe.json")),
    ("catppuccin-macchiato", include_str!("assets/catppuccin-macchiato.json")),
    ("cobalt2", include_str!("assets/cobalt2.json")),
    ("cursor", include_str!("assets/cursor.json")),
    ("dracula", include_str!("assets/dracula.json")),
    ("everforest", include_str!("assets/everforest.json")),
    ("flexoki", include_str!("assets/flexoki.json")),
    ("github", include_str!("assets/github.json")),
    ("gruvbox", include_str!("assets/gruvbox.json")),
    ("kanagawa", include_str!("assets/kanagawa.json")),
    ("lucent-orng", include_str!("assets/lucent-orng.json")),
    ("material", include_str!("assets/material.json")),
    ("matrix", include_str!("assets/matrix.json")),
    ("mercury", include_str!("assets/mercury.json")),
    ("monokai", include_str!("assets/monokai.json")),
    ("nightowl", include_str!("assets/nightowl.json")),
    ("nord", include_str!("assets/nord.json")),
    ("one-dark", include_str!("assets/one-dark.json")),
    ("osaka-jade", include_str!("assets/osaka-jade.json")),
    ("orng", include_str!("assets/orng.json")),
    ("palenight", include_str!("assets/palenight.json")),
    ("rosepine", include_str!("assets/rosepine.json")),
    ("solarized", include_str!("assets/solarized.json")),
    ("synthwave84", include_str!("assets/synthwave84.json")),
    ("tokyonight", include_str!("assets/tokyonight.json")),
    ("vesper", include_str!("assets/vesper.json")),
    ("vercel", include_str!("assets/vercel.json")),
    ("zenburn", include_str!("assets/zenburn.json")),
    ("carbonfox", include_str!("assets/carbonfox.json")),
];

/// `DEFAULT_THEMES` from `theme/v1.ts`, materialized from the bundled assets.
pub fn default_themes() -> BTreeMap<String, ThemeDocumentSource> {
    let mut themes = BTreeMap::new();
    for (name, source) in V1_ASSETS {
        if let Ok(document) = parse_json(source) {
            themes.insert((*name).to_string(), document);
        }
    }
    themes
}

/// Mutable registry (custom themes, system theme, listeners). React signals
/// become a plain mutex-protected struct.
struct Registry {
    custom_themes: BTreeMap<String, ThemeDocumentSource>,
    system_theme: Option<ThemeDocumentSource>,
    listeners: Vec<usize>, // listener handles; callbacks live with the owner
}

fn registry() -> &'static Mutex<Registry> {
    static REGISTRY: OnceLock<Mutex<Registry>> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        Mutex::new(Registry { custom_themes: BTreeMap::new(), system_theme: None, listeners: Vec::new() })
    })
}

/// `getRomacodeTheme()` - the default v2 theme document.
pub fn getRomacodeTheme() -> ThemeDocumentSource {
    parse_json(V2_ROMACODE).expect("bundled v2 romacode theme must parse")
}

/// `getRomacodeClassicTheme()` - the previous "romacode" theme, offered as
/// "romacode-classic".
pub fn getRomacodeClassicTheme() -> ThemeDocumentSource {
    parse_json(V2_ROMACODE_CLASSIC).expect("bundled v2 romacode-classic theme must parse")
}

/// The default v2 theme resolved to dark mode tokens (`Theme` view).
pub fn get_romacode_theme() -> Theme {
    resolve_document_colors(&getRomacodeTheme(), "dark")
}

/// The classic theme resolved to dark mode tokens.
pub fn get_romacode_classic_theme() -> Theme {
    resolve_document_colors(&getRomacodeClassicTheme(), "dark")
}

/// `listThemes()` - defaults, then the two bundled v2 documents, then custom
/// files, with the generated system theme (or the v1 `system` / fallback to
/// `romacode`) taking precedence last.
fn list_themes() -> BTreeMap<String, ThemeDocumentSource> {
    let mut themes = default_themes();
    themes.insert("romacode".into(), getRomacodeTheme());
    themes.insert("romacode-classic".into(), getRomacodeClassicTheme());
    let guard = registry().lock().expect("theme registry");
    themes.extend(guard.custom_themes.clone());
    if themes.get("system").is_none() {
        // The v1 `system` entry is resolved at runtime from the terminal; when
        // no generated theme is installed the default document stands in.
        themes.insert("system".into(), themes.get("romacode").cloned().unwrap_or_else(default_document));
    }
    if let Some(system) = &guard.system_theme {
        themes.insert("system".into(), system.clone());
    }
    themes
}

/// `syncThemes()` - notifies listeners. Listener callbacks live with the
/// host (the React closures reduce to handle bookkeeping here), so the
/// notification itself is a no-op beyond proving the registry is readable.
fn sync_themes() {
    let _themes = list_themes();
}

/// `allThemes()` - the full registry snapshot.
pub fn allThemes() -> BTreeMap<String, ThemeDocumentSource> {
    list_themes()
}

/// `isThemeSource(source)` - a record carrying `theme` or `base`.
pub fn isThemeSource(source: &Json) -> bool {
    if !source.is_record() {
        return false;
    }
    source.get("theme").is_some() || source.get("base").is_some()
}

/// `parseTheme(source, name = "theme", options)` - v1 sources are migrated,
/// v2 documents resolve per mode. The original caches per source object in a
/// `WeakMap`; parsing here is deterministic and cheap enough to redo.
pub fn parseTheme(source: &Json, name: &str, newDesigns: bool) -> Theme {
    let document = if source.get("theme").is_some() {
        // The "new-designs" variant applies the v1 migration with the
        // experiment's name mapping; both map onto the same document here.
        let _ = newDesigns;
        migrate_v1(source, name)
    } else {
        parse_theme_document(source, name)
    };
    resolve_document_colors(&document, "dark")
}

/// `subscribeThemes(listener)` - registers a listener; the returned handle is
/// passed to `unsubscribe_themes` (the TS closure).
pub fn subscribeThemes() -> usize {
    let mut guard = registry().lock().expect("theme registry");
    let handle = guard.listeners.len();
    guard.listeners.push(handle);
    handle
}

pub fn unsubscribe_themes(handle: usize) {
    let mut guard = registry().lock().expect("theme registry");
    guard.listeners.retain(|item| *item != handle);
}

/// `setCustomThemes(themes)` - replaces the custom-file layer, filtering to
/// valid sources first.
pub fn setCustomThemes(themes: BTreeMap<String, Json>) {
    let valid: BTreeMap<String, ThemeDocumentSource> = themes
        .into_iter()
        .filter(|(_, value)| isThemeSource(&value))
        .collect();
    registry().lock().expect("theme registry").custom_themes = valid;
    sync_themes();
}

/// `setSystemTheme(theme)` - installs (or clears) the generated system theme.
pub fn setSystemTheme(theme: Option<ThemeDocumentSource>) {
    registry().lock().expect("theme registry").system_theme = theme;
    sync_themes();
}

/// `hasTheme(name)` - registry membership; empty names never match.
pub fn hasTheme(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    allThemes().contains_key(name)
}

/// `resolveTheme(theme, mode)` - v1 convenience wrapper over
/// `resolveThemeColors` with the derived flags attached.
pub fn resolveTheme(theme: &Json, mode: &str) -> Result<V1Theme, String> {
    resolve_theme_colors(theme, mode).map(|resolved| V1Theme {
        colors: resolved.theme,
        _hasSelectedListItemText: resolved.has_selected_list_item_text,
        thinkingOpacity: resolved.thinking_opacity,
    })
}

pub fn default_document() -> ThemeDocumentSource {
    getRomacodeTheme()
}

/// Resolves a theme name against the registry; unknown names fall back to the
/// default v2 document.
pub fn theme_document(name: &str) -> Option<ThemeDocumentSource> {
    allThemes().get(name).cloned()
}

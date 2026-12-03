//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/theme/resolve.ts`.
//!
//! Two resolvers live here:
//!   1. `resolve_theme_colors()` - the original v1 `ThemeV1Json` resolver with
//!      `defs` chains, ANSI codes, per-mode records and circular-reference
//!      detection (ported 1:1 from `theme/resolve.ts`).
//!   2. `resolve_document_colors()` - the v2 `ThemeDocument` resolver that
//!      flattens token paths (`text.base`, `hue.gray.200`, ...) into RGBA and
//!      backs the `Theme` view used by `theme/component.rs` and the display
//!      components. Includes the std-only JSON reader used by the bundled
//!      theme assets.
//!
// Original imports (mapped to crate modules):
//   import { RGBA } from "@opentui/core"
//   import { ansiToRgba } from "./color"
//   import type { ColorValue, Theme, ThemeV1Json } from "./v1"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeMap;

use super::color::Rgba;

// ------------------------------------------------------------- JSON reader

/// Minimal JSON value (std-only stand-in for `JSON.parse`).
#[derive(Debug, Clone)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(BTreeMap<String, Json>),
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(map) => map.get(key),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_num(&self) -> Option<f64> {
        match self {
            Json::Num(n) => Some(*n),
            _ => None,
        }
    }
    pub fn as_obj(&self) -> Option<&BTreeMap<String, Json>> {
        match self {
            Json::Obj(map) => Some(map),
            _ => None,
        }
    }
    pub fn as_arr(&self) -> Option<&Vec<Json>> {
        match self {
            Json::Arr(v) => Some(v),
            _ => None,
        }
    }
    /// `isRecord` - an object with no array/array semantics.
    pub fn is_record(&self) -> bool {
        matches!(self, Json::Obj(_))
    }
}

pub fn parse_json(input: &str) -> Result<Json, String> {
    let bytes: Vec<char> = input.chars().collect();
    let mut pos = 0usize;
    let value = parse_value(&bytes, &mut pos)?;
    skip_ws(&bytes, &mut pos);
    Ok(value)
}

fn skip_ws(b: &[char], pos: &mut usize) {
    while *pos < b.len() && b[*pos].is_whitespace() {
        *pos += 1;
    }
}

fn parse_value(b: &[char], pos: &mut usize) -> Result<Json, String> {
    skip_ws(b, pos);
    if *pos >= b.len() {
        return Err("unexpected end of input".into());
    }
    match b[*pos] {
        '{' => parse_obj(b, pos),
        '[' => parse_arr(b, pos),
        '"' => Ok(Json::Str(parse_string(b, pos)?)),
        't' => {
            expect(b, pos, "true")?;
            Ok(Json::Bool(true))
        }
        'f' => {
            expect(b, pos, "false")?;
            Ok(Json::Bool(false))
        }
        'n' => {
            expect(b, pos, "null")?;
            Ok(Json::Null)
        }
        _ => parse_num(b, pos),
    }
}

fn expect(b: &[char], pos: &mut usize, word: &str) -> Result<(), String> {
    let end = *pos + word.chars().count();
    if b[*pos..end.min(b.len())].iter().collect::<String>() == word {
        *pos = end;
        Ok(())
    } else {
        Err(format!("expected `{word}`"))
    }
}

fn parse_obj(b: &[char], pos: &mut usize) -> Result<Json, String> {
    *pos += 1; // {
    let mut map = BTreeMap::new();
    skip_ws(b, pos);
    if *pos < b.len() && b[*pos] == '}' {
        *pos += 1;
        return Ok(Json::Obj(map));
    }
    loop {
        skip_ws(b, pos);
        let key = parse_string(b, pos)?;
        skip_ws(b, pos);
        if *pos >= b.len() || b[*pos] != ':' {
            return Err("expected `:`".into());
        }
        *pos += 1;
        let value = parse_value(b, pos)?;
        map.insert(key, value);
        skip_ws(b, pos);
        match b.get(*pos) {
            Some(',') => *pos += 1,
            Some('}') => {
                *pos += 1;
                return Ok(Json::Obj(map));
            }
            _ => return Err("expected `,` or `}`".into()),
        }
    }
}

fn parse_arr(b: &[char], pos: &mut usize) -> Result<Json, String> {
    *pos += 1; // [
    let mut items = Vec::new();
    skip_ws(b, pos);
    if *pos < b.len() && b[*pos] == ']' {
        *pos += 1;
        return Ok(Json::Arr(items));
    }
    loop {
        items.push(parse_value(b, pos)?);
        skip_ws(b, pos);
        match b.get(*pos) {
            Some(',') => *pos += 1,
            Some(']') => {
                *pos += 1;
                return Ok(Json::Arr(items));
            }
            _ => return Err("expected `,` or `]`".into()),
        }
    }
}

fn parse_string(b: &[char], pos: &mut usize) -> Result<String, String> {
    if b.get(*pos) != Some(&'"') {
        return Err("expected string".into());
    }
    *pos += 1;
    let mut out = String::new();
    while *pos < b.len() {
        let c = b[*pos];
        *pos += 1;
        match c {
            '"' => return Ok(out),
            '\\' => {
                let esc = *b.get(*pos).ok_or("bad escape")?;
                *pos += 1;
                match esc {
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    'r' => out.push('\r'),
                    'b' => out.push('\u{8}'),
                    'f' => out.push('\u{c}'),
                    '/' => out.push('/'),
                    '\\' => out.push('\\'),
                    '"' => out.push('"'),
                    'u' => {
                        let hex: String = b[*pos..(*pos + 4).min(b.len())].iter().collect();
                        *pos += 4;
                        let code = u32::from_str_radix(&hex, 16).map_err(|_| "bad \\u".to_string())?;
                        out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                    }
                    other => return Err(format!("bad escape `{other}`")),
                }
            }
            other => out.push(other),
        }
    }
    Err("unterminated string".into())
}

fn parse_num(b: &[char], pos: &mut usize) -> Result<Json, String> {
    let start = *pos;
    while *pos < b.len() && (b[*pos].is_ascii_digit() || matches!(b[*pos], '-' | '+' | '.' | 'e' | 'E')) {
        *pos += 1;
    }
    let text: String = b[start..*pos].iter().collect();
    text.parse::<f64>().map(Json::Num).map_err(|_| format!("bad number `{text}`"))
}

// ------------------------------------------- v1 resolver (original TS port)

/// Result of the original `resolveThemeColors(theme, mode)`:
/// - `theme`: every `ThemeColor` key resolved to RGBA,
/// - `hasSelectedListItemText`: whether the source defined the token,
/// - `thinkingOpacity`: `theme.thinkingOpacity ?? 0.6`.
pub struct ResolvedColors {
    pub theme: BTreeMap<String, Rgba>,
    pub has_selected_list_item_text: bool,
    pub thinking_opacity: f64,
}

/// `resolveThemeColors(theme, mode, resolveAnsi = ansiToRgba)` - the original
/// v1 resolver. A `ColorValue` is either a hex/named string reference (looked
/// up in `defs` then `theme`), a number (terminal ANSI code), or a record
/// keyed by mode (`{ dark: ..., light: ... }`). Named references that loop
/// are rejected, exactly like the original `Error`.
pub fn resolve_theme_colors(
    theme: &Json,
    mode: &str,
) -> Result<ResolvedColors, String> {
    resolve_theme_colors_with(theme, mode, &ansiToRgba)
}

pub fn resolve_theme_colors_with(
    theme: &Json,
    mode: &str,
    resolve_ansi: &dyn Fn(i64) -> Rgba,
) -> Result<ResolvedColors, String> {
    let defs = theme.get("defs").cloned().unwrap_or(Json::Obj(BTreeMap::new()));
    let palette = theme
        .get("theme")
        .cloned()
        .unwrap_or(Json::Obj(BTreeMap::new()));
    let theme_obj = palette.as_obj().ok_or("theme.theme must be a record")?;

    fn resolve_color(
        color: &Json,
        mode: &str,
        defs: &Json,
        palette: &Json,
        resolve_ansi: &dyn Fn(i64) -> Rgba,
        chain: &mut Vec<String>,
    ) -> Result<Rgba, String> {
        match color {
            Json::Str(s) => {
                if s == "transparent" || s == "none" {
                    return Ok(Rgba::from_values(0.0, 0.0, 0.0, 0.0));
                }
                if let Some(hex) = s.strip_prefix('#') {
                    return Ok(Rgba::from_hex(&format!("#{hex}")));
                }
                if chain.iter().any(|seen| seen == s) {
                    let mut cycle = chain.clone();
                    cycle.push(s.clone());
                    return Err(format!("Circular color reference: {}", cycle.join(" -> ")));
                }
                let next = defs
                    .get(s)
                    .or_else(|| palette.get(s))
                    .ok_or_else(|| format!("Color reference \"{s}\" not found in defs or theme"))?;
                chain.push(s.clone());
                let resolved = resolve_color(next, mode, defs, palette, resolve_ansi, chain);
                chain.pop();
                resolved
            }
            Json::Num(code) => Ok(resolve_ansi(*code as i64)),
            Json::Obj(_) => {
                let per_mode = color.get(mode).ok_or("mode record without the active mode")?;
                resolve_color(per_mode, mode, defs, palette, resolve_ansi, chain)
            }
            _ => Err("unsupported color value".into()),
        }
    }

    let mut resolved: BTreeMap<String, Rgba> = BTreeMap::new();
    let mut chain: Vec<String> = Vec::new();
    for (key, value) in theme_obj {
        // Skipped by the original filter, re-derived below.
        if key == "selectedListItemText" || key == "backgroundMenu" || key == "thinkingOpacity" {
            continue;
        }
        let color = resolve_color(value, mode, &defs, &palette, resolve_ansi, &mut chain)?;
        resolved.insert(key.clone(), color);
    }

    let has_selected_list_item_text = theme_obj.contains_key("selectedListItemText");
    let selected_list_item_text = if has_selected_list_item_text {
        resolve_color(
            theme_obj.get("selectedListItemText").unwrap(),
            mode,
            &defs,
            &palette,
            resolve_ansi,
            &mut chain,
        )?
    } else {
        *resolved.get("background").unwrap_or(&Rgba::transparent())
    };
    let background_menu = match theme_obj.get("backgroundMenu") {
        Some(value) => resolve_color(value, mode, &defs, &palette, resolve_ansi, &mut chain)?,
        None => *resolved.get("backgroundElement").unwrap_or(&Rgba::transparent()),
    };
    resolved.insert("selectedListItemText".into(), selected_list_item_text);
    resolved.insert("backgroundMenu".into(), background_menu);

    let thinking_opacity = theme_obj.get("thinkingOpacity").and_then(|j| j.as_num()).unwrap_or(0.6);

    Ok(ResolvedColors {
        theme: resolved,
        has_selected_list_item_text,
        thinking_opacity,
    })
}

/// `resolveTheme(theme, mode)` - the convenience export wrapping
/// `resolveThemeColors` plus the two derived flags.
pub fn resolve_v1_theme(theme: &Json, mode: &str) -> Result<V1Theme, String> {
    let resolved = resolve_theme_colors(theme, mode)?;
    Ok(V1Theme {
        colors: resolved.theme,
        _hasSelectedListItemText: resolved.has_selected_list_item_text,
        thinkingOpacity: resolved.thinking_opacity,
    })
}

/// The v1 `Theme` shape: color map plus the underscore-prefixed flag and the
/// thinking opacity carried alongside (matching the original spread).
#[derive(Debug, Clone)]
pub struct V1Theme {
    pub colors: BTreeMap<String, Rgba>,
    pub _hasSelectedListItemText: bool,
    pub thinkingOpacity: f64,
}

impl V1Theme {
    pub fn get(&self, name: &str) -> Rgba {
        self.colors.get(name).copied().unwrap_or_else(Rgba::transparent)
    }
}

// ------------------------------------------ v2 document resolver (flattened)

/// A resolved v2 theme: every token path flattened to its RGBA, e.g.
/// `text.base`, `background.raised.base`, `hue.neutral.200`, `syntax.keyword`.
#[derive(Debug, Clone)]
pub struct Theme {
    pub name: String,
    pub mode: &'static str,
    pub tokens: BTreeMap<String, Rgba>,
    pub categorical: Vec<Rgba>,
}

impl Theme {
    pub fn get(&self, path: &str) -> Rgba {
        if let Some(color) = self.tokens.get(path) {
            return *color;
        }
        // Component accessors name variants without the `$` (`focused`,
        // `selected`, `hovered`); the theme documents store them with it.
        if let Some((head, last)) = path.rsplit_once('.') {
            let variant = if let Some(stripped) = last.strip_prefix('$') {
                format!("{head}.{stripped}")
            } else {
                format!("{head}.${last}")
            };
            if let Some(color) = self.tokens.get(&variant) {
                return *color;
            }
        }
        Rgba::transparent()
    }

    pub fn hue(&self, family: &str, step: &str) -> Rgba {
        self.get(&format!("hue.{family}.{step}"))
    }

    /// `theme.increase()` - lighten toward white. `theme.decrease()` inverts.
    pub fn increase(&self, c: Rgba, step: f32) -> Rgba {
        blend(c, Rgba::from_ints(255, 255, 255), 1.0 / (2.0 + step))
    }
    pub fn decrease(&self, c: Rgba, step: f32) -> Rgba {
        blend(c, Rgba::from_ints(0, 0, 0), 1.0 / (2.0 + step))
    }

    // Typed accessors used by the display components.
    pub fn text_base(&self) -> Rgba {
        self.get("text.base")
    }
    pub fn text_muted(&self) -> Rgba {
        self.get("text.muted")
    }
    pub fn background_base(&self) -> Rgba {
        self.get("background.base")
    }
    pub fn background_raised(&self) -> Rgba {
        self.get("background.raised.base")
    }
    pub fn background_raised_high(&self) -> Rgba {
        self.get("background.raised.high")
    }
    pub fn border(&self) -> Rgba {
        self.get("border.base")
    }
    pub fn scrollbar(&self) -> Rgba {
        self.get("scrollbar.base")
    }
    pub fn action_selected(&self) -> Rgba {
        self.get("text.action.primary.$selected")
    }
    pub fn feedback(&self, kind: &str) -> Rgba {
        self.get(&format!("text.feedback.{kind}.base"))
    }
}

fn blend(a: Rgba, b: Rgba, t: f32) -> Rgba {
    Rgba::from_values(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a,
    )
}

const HUE_FAMILIES: [&str; 7] = ["gray", "red", "orange", "green", "cyan", "blue", "purple"];
const HUE_STEPS: [&str; 9] = ["100", "200", "300", "400", "500", "600", "700", "800", "900"];

fn merge(base: Option<&Json>, mode: Option<&Json>) -> BTreeMap<String, Json> {
    let mut out = BTreeMap::new();
    if let Some(Json::Obj(map)) = base {
        for (k, v) in map {
            out.insert(k.clone(), v.clone());
        }
    }
    if let Some(Json::Obj(map)) = mode {
        for (k, v) in map {
            out.insert(k.clone(), v.clone());
        }
    }
    out
}

fn flatten(prefix: &str, value: &Json, out: &mut BTreeMap<String, Json>) {
    match value {
        Json::Obj(map) => {
            for (k, v) in map {
                let key = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
                flatten(&key, v, out);
            }
        }
        other => {
            out.insert(prefix.to_string(), other.clone());
        }
    }
}

/// `resolveThemeColors(document, mode)` for v2 documents - `$hue.*` references
/// are looked up in the merged hue table (mode overlay wins over base), hex
/// values pass through.
pub fn resolve_document_colors(document: &Json, mode: &'static str) -> Theme {
    let base = document.get("base");
    let overlay = document.get(mode);
    let merged = merge(base, overlay);

    // Hue table: `$hue.gray.200` etc. Hue families may live in `hue` (v1 style)
    // or directly in the mode section (v2 style). Alias families inside `hue`
    // (accent/interactive/neutral -> `$hue.<family>`) are recorded too.
    let mut hues: BTreeMap<String, Json> = BTreeMap::new();
    let mut alias_sources: BTreeMap<String, String> = BTreeMap::new();
    if let Some(Json::Obj(hue)) = merged.get("hue") {
        for (family, steps) in hue {
            if let Some(alias_value) = steps.as_str() {
                alias_sources.insert(family.clone(), alias_value.trim_start_matches("$hue.").to_string());
                continue;
            }
            if let Some(step_map) = steps.as_obj() {
                for (step, hex) in step_map {
                    hues.insert(format!("{family}.{step}"), hex.clone());
                }
            }
        }
    }
    for family in HUE_FAMILIES {
        if let Some(Json::Obj(steps)) = merged.get(family) {
            for (step, hex) in steps {
                hues.insert(format!("{family}.{step}"), hex.clone());
            }
        }
    }
    // Alias families: accent/interactive/neutral point at real hue families,
    // either inside the mode's `hue` object (v2) or at the mode top level (v1).
    for alias in ["accent", "interactive", "neutral"] {
        let source = alias_sources
            .get(alias)
            .cloned()
            .or_else(|| merged.get(alias).and_then(|j| j.as_str()).map(|s| s.trim_start_matches("$hue.").to_string()));
        if let Some(family) = source {
            for step in HUE_STEPS {
                if let Some(hex) = hues.get(&format!("{family}.{step}")).cloned() {
                    hues.entry(format!("{alias}.{step}")).or_insert(hex);
                }
            }
        }
    }

    let mut flat: BTreeMap<String, Json> = BTreeMap::new();
    for (k, v) in &merged {
        if k == "hue" || HUE_FAMILIES.contains(&k.as_str()) {
            continue;
        }
        flatten(k, v, &mut flat);
    }

    fn resolve(raw: &str, hues: &BTreeMap<String, Json>, flat: &BTreeMap<String, Json>, depth: u32) -> Rgba {
        if depth > 8 {
            return Rgba::transparent();
        }
        if raw == "transparent" {
            return Rgba::transparent();
        }
        if let Some(hex) = raw.strip_prefix('#') {
            return Rgba::from_hex(&format!("#{hex}"));
        }
        if let Some(path) = raw.strip_prefix("$hue.") {
            if let Some(found) = hues.get(path) {
                if let Some(inner) = found.as_str() {
                    if inner != raw {
                        return resolve(inner, hues, flat, depth + 1);
                    }
                }
            }
        }
        if let Some(path) = raw.strip_prefix('$') {
            // References into the token tree, e.g. `$text.base`.
            if let Some(found) = flat.get(path) {
                if let Some(s) = found.as_str() {
                    if s != raw {
                        return resolve(s, hues, flat, depth + 1);
                    }
                }
            }
        }
        Rgba::transparent()
    }
    let resolve_ref = |raw: &str| resolve(raw, &hues, &flat, 0);

    let mut tokens: BTreeMap<String, Rgba> = BTreeMap::new();
    for (path, raw) in &flat {
        if let Some(s) = raw.as_str() {
            tokens.insert(path.clone(), resolve_ref(s));
        }
    }
    for family in HUE_FAMILIES {
        for step in HUE_STEPS {
            let key = format!("hue.{family}.{step}");
            if let Some(raw) = hues.get(&format!("{family}.{step}")).and_then(|j| j.as_str()) {
                tokens.entry(key).or_insert_with(|| resolve_ref(raw));
            }
        }
    }
    for alias in ["accent", "interactive", "neutral"] {
        for step in HUE_STEPS {
            let key = format!("hue.{alias}.{step}");
            if let Some(raw) = hues.get(&format!("{alias}.{step}")).and_then(|j| j.as_str()) {
                tokens.entry(key).or_insert_with(|| resolve_ref(raw));
            }
        }
    }

    let categorical_names: Vec<String> = merged
        .get("categorical")
        .and_then(|j| j.as_arr())
        .map(|items| items.iter().filter_map(|i| i.as_str().map(String::from)).collect())
        .unwrap_or_default();
    let mut categorical = Vec::new();
    for name in &categorical_names {
        for step in ["400", "200", "500"] {
            if let Some(raw) = hues.get(&format!("{name}.{step}")).and_then(|j| j.as_str()) {
                categorical.push(resolve_ref(raw));
                break;
            }
        }
    }

    let name = document
        .get("$name")
        .or_else(|| document.get("name"))
        .and_then(|j| j.as_str())
        .unwrap_or("romacode")
        .to_string();

    Theme { name, mode, tokens, categorical }
}

/// `parseThemeDocument(source, name)` - normalizes a source document: v1
/// sources (those carrying a `theme` map) are migrated, v2 documents pass
/// through with the resolved name stamped as `$name`.
pub fn parse_theme_document(source: &Json, name: &str) -> Json {
    if source.get("theme").is_some() {
        return migrate_v1(source, name);
    }
    let mut document = source.clone();
    if let Json::Obj(map) = &mut document {
        map.insert("$name".into(), Json::Str(name.to_string()));
    }
    document
}

/// `migrateV1` - lifts a v1 `ThemeV1Json` into a v2 `ThemeDocument` by
/// resolving the v1 palette (per mode) and emitting flat token entries for
/// the well-known v1 color names. The upstream name-mapping table
/// (`@romacode/theme/tui`) maps additional aliases; v1 names resolve
/// directly here.
pub fn migrate_v1(source: &Json, name: &str) -> Json {
    let mut document: BTreeMap<String, Json> = BTreeMap::new();
    document.insert("$name".into(), Json::Str(name.to_string()));
    for mode in ["dark", "light"] {
        let mut section: BTreeMap<String, Json> = BTreeMap::new();
        if let Ok(resolved) = resolve_theme_colors(source, mode) {
            for (key, color) in &resolved.theme {
                let (r, g, b) = color.to_rgb8();
                section.insert(
                    key.clone(),
                    Json::Str(format!("#{r:02x}{g:02x}{b:02x}")),
                );
            }
        }
        document.insert(mode.into(), Json::Obj(section));
    }
    Json::Obj(document)
}

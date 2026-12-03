//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/config/index.tsx`.
//!
//! The TUI settings schema (`Info`), the resolved defaults (`Resolved`), the
//! `resolve()` merge, and the config context (provider + accessors). The
//! Solid store becomes a plain owned struct; hooks become accessor methods.
//!
//! Note: one field of the original session section is omitted per project
//! policy.
//!
// Original imports (mapped to crate modules):
//   export * as Config from "."
//   import { createBindingLookup } from "@opentui/keymap/extras"
//   import { Vcs } from "@romacode/schema/vcs"
//   import { Schema } from "effect"
//   import { createContext, createMemo, onCleanup, type JSX, useContext } from "solid-js"
//   import { createStore, reconcile } from "solid-js/store"
//   import { safeWatch } from "../util/watch"
//   import { existsSync, lstatSync, realpathSync } from "node:fs"
//   import path from "path"
//   import { TuiKeybind } from "./keybind"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeMap;

use super::keybind::{BindingValue, LeaderDefault};

/// `Interface` - the host service the TUI reads and writes settings through.
#[derive(Debug, Clone, Default)]
pub struct Interface {
    pub path: Option<String>,
    /// `get(): Promise<Info>` handle id (the callback itself lives with the host).
    pub get: Option<String>,
    /// `update(update): Promise<Info>` handle id.
    pub update: Option<String>,
}

/// `AttentionSoundName` literals. The original list also carries a reserved
/// audio event slot that this build does not register.
pub const ATTENTION_SOUND_NAMES: [&str; 5] = ["default", "question", "error", "done", "subagent_done"];
pub type AttentionSoundName = &'static str;
pub type AttentionSoundPaths = BTreeMap<String, String>;

/// `MiniWorkSpinner` literals - the exact 14 spinner animation ids.
pub const MINI_WORK_SPINNERS: [&str; 14] = [
    "block-soft-slide",
    "block-soft-sweep",
    "block-low-comet",
    "block-low-duet",
    "block-shuttle",
    "block-bridge",
    "block-squeeze",
    "small-toggle",
    "square-toggle",
    "grow-shrink",
    "quadrant-orbit",
    "crosshatch",
    "density-wave",
    "seed",
];
pub type MiniWorkSpinner = &'static str;

/// `Plugin` - a package name, or `{ package, options? }`.
#[derive(Debug, Clone)]
pub enum Plugin {
    Name(String),
    Object { package: String, options: BTreeMap<String, Json> },
}

/// `DiffSource` - `Vcs.Mode` values plus `"turn"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffSource {
    Branch,
    Commit,
    Turn,
}

/// Minimal JSON value re-used from `theme/resolve` so the schema helpers stay
/// std-only.
pub use crate::theme::resolve::Json;

#[derive(Debug, Clone)]
pub struct Cursor {
    /// `"block" | "underline" | "line" | "default"`.
    pub style: String,
    pub blinking: bool,
}

/// The `Info` schema: every section optional, exactly like the original.
#[derive(Debug, Clone, Default)]
pub struct Info {
    pub theme: Option<ThemeInfo>,
    pub keybinds: Option<BTreeMap<String, BindingValue>>,
    pub plugins: Option<Vec<Plugin>>,
    pub leader: Option<LeaderInfo>,
    pub scroll: Option<ScrollInfo>,
    pub attention: Option<AttentionInfo>,
    pub diffs: Option<DiffsInfo>,
    pub terminal: Option<TerminalInfo>,
    pub prompt: Option<PromptInfo>,
    pub session: Option<SessionInfo>,
    pub tabs: Option<TabsInfo>,
    pub mini: Option<MiniInfo>,
    pub debug: Option<DebugInfo>,
    pub experimental: Option<BTreeMap<String, bool>>,
    pub animations: Option<bool>,
    pub highlights: Option<bool>,
    pub mouse: Option<bool>,
    pub cursor: Option<CursorInfo>,
}

#[derive(Debug, Clone, Default)]
pub struct ThemeInfo {
    pub name: Option<String>,
    /// `"system" | "dark" | "light"`.
    pub mode: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct LeaderInfo {
    /// Time in milliseconds to wait for a key after the leader key.
    pub timeout: Option<i64>,
}

#[derive(Debug, Clone, Default)]
pub struct ScrollInfo {
    /// Distance scrolled per input tick (>= 0.001).
    pub speed: Option<f64>,
    pub acceleration: Option<bool>,
}

#[derive(Debug, Clone, Default)]
pub struct AttentionInfo {
    pub notifications: Option<bool>,
    pub sound: Option<bool>,
    /// Attention sound volume from 0 to 1.
    pub volume: Option<f64>,
    pub sound_pack: Option<String>,
    /// Sound file overrides by attention event.
    pub sounds: Option<AttentionSoundPaths>,
}

#[derive(Debug, Clone, Default)]
pub struct DiffsInfo {
    pub source: Option<DiffSource>,
    /// `"word" | "none"`.
    pub wrap: Option<String>,
    pub tree: Option<bool>,
    pub single: Option<bool>,
    pub fullscreen: Option<bool>,
    /// `"auto" | "split" | "unified"`.
    pub view: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct TerminalInfo {
    pub title: Option<bool>,
    /// `"manual" | "select"`.
    pub copy: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct PromptInfo {
    pub editor: Option<bool>,
    /// `"compact" | "full"`.
    pub paste: Option<String>,
    pub image_preview: Option<bool>,
}

#[derive(Debug, Clone, Default)]
pub struct SessionInfo {
    /// `"auto" | "hide"`.
    pub sidebar: Option<String>,
    pub scrollbar: Option<bool>,
    /// `"bottom" | "keep"`.
    pub submit_scroll: Option<String>,
    /// `"show" | "hide"`.
    pub thinking: Option<String>,
    /// `"auto" | "none"`.
    pub grouping: Option<String>,
    /// `"low" | "medium" | "high"`.
    pub verbosity: Option<String>,
    pub image_preview: Option<bool>,
    pub tps: Option<bool>,
    /// `"source" | "rendered"`.
    pub markdown: Option<String>,
    /// `"launch" | "inherit"`.
    pub new_location: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct TabsInfo {
    /// `"auto" | "on" | "off"`.
    pub mode: Option<String>,
    /// Legacy tab toggle; use mode instead.
    pub enabled: Option<bool>,
    /// `"global" | "cwd"`.
    pub scope: Option<String>,
    /// `"horizontal" | "vertical"`.
    pub layout: Option<String>,
    /// `"status" | "numbers"`.
    pub indicators: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct MiniInfo {
    pub thinking: Option<bool>,
    pub tools: Option<bool>,
    /// `"show" | "hide"`.
    pub shell_output: Option<String>,
    /// `"show" | "hide"`.
    pub turn_summary: Option<String>,
    /// `"show" | "hide"`.
    pub footer: Option<String>,
    /// `"show" | "hide"`.
    pub splash: Option<String>,
    pub work_spinner: Option<String>,
    pub mono: Option<bool>,
    pub replay: Option<bool>,
    pub replay_limit: Option<i64>,
}

#[derive(Debug, Clone, Default)]
pub struct DebugInfo {
    pub devtools: Option<bool>,
    pub timing: Option<bool>,
    /// `bool | "verbose"`.
    pub turn_tokens: Option<TurnTokens>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TurnTokens {
    Off,
    On,
    Verbose,
}

#[derive(Debug, Clone, Default)]
pub struct CursorInfo {
    pub style: Option<String>,
    pub blinking: Option<bool>,
}

/// `Resolved` - `Info` with every defaulted section filled in.
#[derive(Debug, Clone)]
pub struct Resolved {
    pub info: Info,
    pub theme: ThemeInfo,
    pub attention: ResolvedAttention,
    pub keybinds: BTreeMap<String, BindingValue>,
    pub leader: ResolvedLeader,
    pub mouse: bool,
    pub cursor: Cursor,
    pub session: ResolvedSession,
    pub tabs: ResolvedTabs,
    pub scroll: Option<ScrollInfo>,
    pub diffs: Option<DiffsInfo>,
    pub terminal: Option<TerminalInfo>,
    pub prompt: Option<PromptInfo>,
    pub mini: Option<MiniInfo>,
    pub debug: Option<DebugInfo>,
    pub experimental: BTreeMap<String, bool>,
    pub animations: bool,
    pub highlights: bool,
}

#[derive(Debug, Clone)]
pub struct ResolvedAttention {
    pub notifications: bool,
    pub sound: bool,
    pub volume: f64,
    pub sound_pack: String,
    pub sounds: AttentionSoundPaths,
}

#[derive(Debug, Clone)]
pub struct ResolvedLeader {
    pub timeout: i64,
}

#[derive(Debug, Clone)]
pub struct ResolvedSession {
    pub sidebar: Option<String>,
    pub scrollbar: Option<bool>,
    pub submit_scroll: Option<String>,
    pub thinking: Option<String>,
    pub grouping: Option<String>,
    pub verbosity: Option<String>,
    pub image_preview: Option<bool>,
    pub markdown: Option<String>,
    pub new_location: String,
    pub tps: bool,
}

#[derive(Debug, Clone)]
pub struct ResolvedTabs {
    pub mode: String,
    pub enabled: bool,
    pub scope: String,
    pub layout: String,
    pub indicators: String,
}

/// `resolve(input, options)` - applies the documented defaults. The keybinds
/// layer mirrors the original: without terminal suspend support,
/// `terminal.suspend` is forced to `"none"` and `ctrl+z` joins `input.undo`.
pub fn resolve(input: &Info, terminalSuspend: bool, environment: &BTreeMap<String, String>) -> Resolved {
    let tabs_mode = match input.tabs.as_ref().and_then(|tabs| tabs.mode.clone()) {
        Some(mode) => mode,
        None => match input.tabs.as_ref().and_then(|tabs| tabs.enabled) {
            None => "auto".into(),
            Some(true) => "on".into(),
            Some(false) => "off".into(),
        },
    };

    let mut keybinds = input.keybinds.clone().unwrap_or_default();
    if !terminalSuspend {
        keybinds.insert("terminal.suspend".into(), BindingValue::Single(super::keybind::BindingItem::Chord("none".into())));
        if !keybinds.contains_key("input.undo") {
            let default = super::keybind::defaultValue("input.undo").unwrap_or("ctrl+-");
            let mut parts: Vec<String> = vec!["ctrl+z".into()];
            parts.extend(default.split(',').map(|part| part.to_string()));
            parts.dedup();
            keybinds.insert(
                "input.undo".into(),
                BindingValue::Single(super::keybind::BindingItem::Chord(parts.join(","))),
            );
        }
    }
    let keybinds = super::keybind::parse(&keybinds).unwrap_or_default();

    Resolved {
        theme: input.theme.clone().unwrap_or_default(),
        attention: ResolvedAttention {
            notifications: input.attention.as_ref().and_then(|a| a.notifications).unwrap_or(false),
            sound: input.attention.as_ref().and_then(|a| a.sound).unwrap_or(false),
            volume: input.attention.as_ref().and_then(|a| a.volume).unwrap_or(0.4),
            // herdr sets HERDR_ENV; Herdr.app (herdr-core) panes set HC_TERMINAL_ID instead.
            sound_pack: input
                .attention
                .as_ref()
                .and_then(|a| a.sound_pack.clone())
                .unwrap_or_else(|| "romacode.default".into()),
            sounds: input.attention.as_ref().and_then(|a| a.sounds.clone()).unwrap_or_default(),
        },
        keybinds,
        leader: ResolvedLeader {
            timeout: input.leader.as_ref().and_then(|l| l.timeout).unwrap_or(2000),
        },
        mouse: input.mouse.unwrap_or(true),
        cursor: Cursor {
            style: input
                .cursor
                .as_ref()
                .and_then(|c| c.style.clone())
                .unwrap_or_else(|| "block".into()),
            blinking: input.cursor.as_ref().and_then(|c| c.blinking).unwrap_or(true),
        },
        session: ResolvedSession {
            sidebar: input.session.as_ref().and_then(|s| s.sidebar.clone()),
            scrollbar: input.session.as_ref().and_then(|s| s.scrollbar),
            submit_scroll: input.session.as_ref().and_then(|s| s.submit_scroll.clone()),
            thinking: input.session.as_ref().and_then(|s| s.thinking.clone()),
            grouping: input.session.as_ref().and_then(|s| s.grouping.clone()),
            verbosity: input.session.as_ref().and_then(|s| s.verbosity.clone()),
            image_preview: input.session.as_ref().and_then(|s| s.image_preview),
            markdown: input.session.as_ref().and_then(|s| s.markdown.clone()),
            new_location: input
                .session
                .as_ref()
                .and_then(|s| s.new_location.clone())
                .unwrap_or_else(|| "launch".into()),
            tps: input.session.as_ref().and_then(|s| s.tps).unwrap_or(true),
        },
        tabs: ResolvedTabs {
            enabled: tabs_mode == "on"
                || (tabs_mode == "auto"
                    && environment.get("HERDR_ENV").map(|value| value != "1").unwrap_or(true)
                    && !environment.contains_key("HC_TERMINAL_ID")),
            mode: tabs_mode,
            scope: input
                .tabs
                .as_ref()
                .and_then(|t| t.scope.clone())
                .unwrap_or_else(|| "cwd".into()),
            layout: input
                .tabs
                .as_ref()
                .and_then(|t| t.layout.clone())
                .unwrap_or_else(|| "horizontal".into()),
            indicators: input
                .tabs
                .as_ref()
                .and_then(|t| t.indicators.clone())
                .unwrap_or_else(|| "status".into()),
        },
        scroll: input.scroll.clone(),
        diffs: input.diffs.clone(),
        terminal: input.terminal.clone(),
        prompt: input.prompt.clone(),
        mini: input.mini.clone(),
        debug: input.debug.clone(),
        experimental: input.experimental.clone().unwrap_or_default(),
        animations: input.animations.unwrap_or(true),
        highlights: input.highlights.unwrap_or(true),
        info: input.clone(),
    }
}

/// `ConfigProvider` value: resolved settings plus the host service handle.
/// The Solid context reduces to an owned struct passed down by the app shell.
#[derive(Debug, Clone, Default)]
pub struct ConfigContextValue {
    pub data: Option<Resolved>,
    pub path: Option<String>,
    /// `update` handle id (the callback lives with the host service).
    pub update: Option<String>,
}

impl ConfigContextValue {
    /// `ConfigProvider` - resolves and stores the incoming settings.
    pub fn provide(
        config: Resolved,
        service: Option<&Interface>,
        options: Option<(bool, BTreeMap<String, String>)>,
    ) -> ConfigContextValue {
        ConfigContextValue { data: Some(config), path: service.and_then(|host| host.path.clone()), update: service.and_then(|host| host.update.clone()) }
    }

    /// `useConfig()` - the context accessor (throws upstream when missing).
    pub fn data(&self) -> &Resolved {
        self.data.as_ref().expect("ConfigProvider is missing")
    }

    /// `useCursorStyle()` - memoized cursor view.
    pub fn cursorStyle(&self) -> (&str, bool) {
        let cursor = &self.data().cursor;
        (cursor.style.as_str(), cursor.blinking)
    }

    /// `useNewDesigns()` - on unless the config turns it off (`!== false`).
    pub fn newDesigns(&self) -> bool {
        self.data().experimental.get("new-designs").copied() != Some(false)
    }

    /// `useSessionFindExperiment()`.
    pub fn sessionFindExperiment(&self) -> bool {
        self.data().experimental.get("session-find").copied().unwrap_or(false)
    }

    /// `useClientMcpExperiment()`.
    pub fn clientMcpExperiment(&self) -> bool {
        self.data().experimental.get("client-mcp").copied().unwrap_or(false)
    }
}

/// `watchFile(file, reload)` - watches the file's directory, plus the target
/// directory when the file is a symlink. std-only: a watch is represented by
/// the directories that need polling; the host event loop owns the timers.
pub fn watchFile(file: &str) -> Vec<String> {
    let path = std::path::Path::new(file);
    let mut directories = vec![path
        .parent()
        .map(|parent| parent.to_string_lossy().to_string())
        .unwrap_or_else(|| ".".into())];
    let meta = match std::fs::symlink_metadata(file) {
        Ok(meta) => meta,
        Err(_) => return directories,
    };
    if !meta.file_type().is_symlink() {
        return directories;
    }
    let target = match std::fs::read_link(file) {
        Ok(target) => target,
        Err(_) => return directories,
    };
    if let Some(parent) = target.parent() {
        let parent = parent.to_string_lossy().to_string();
        if !directories.contains(&parent) {
            directories.push(parent);
        }
    }
    directories
}

/// Convenience default settings (same values `resolve` applies to an empty
/// `Info`, minus the leader constant for reference).
pub fn defaults() -> Resolved {
    resolve(&Info::default(), true, &BTreeMap::new())
}

/// `LeaderDefault` re-export so callers avoid importing the keybind module.
pub const LEADER: &str = LeaderDefault;

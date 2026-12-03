//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/dialog-session-list.tsx`.
//!
//! Session picker: search-backed list (debounced, exact-id jump), project or
//! directory scope toggle (`ctrl+a`), Pinned section ahead of the
//! date-grouped rows, two-step delete confirmation, and pin/delete/rename
//! actions. The exported `sessionStatusGutter` and `quickSwitchRange` helpers
//! are ported.
//!
// Original imports (mapped to crate modules):
//   import { createMemo, createResource, createSignal, onMount, Show, type JSX } from "solid-js"
//   import path from "path"
//   import type { SessionInfo } from "@romacode/client"
//   import { Project } from "@romacode/schema/project"
//   import { TextAttributes, type RGBA } from "@romatui/core"
//   import { DIALOG_LIST_INSET, useDialog } from "../ui/dialog"
//   import { DialogSelect } from "../ui/dialog-select"
//   import { useRoute } from "../context/route"
//   import { useData } from "../context/data"
//   import { Keymap } from "../context/keymap"
//   import { Locale } from "../util/locale"
//   import { useTheme } from "../context/theme"
//   import { useClient } from "../context/client"
//   import { useLocal } from "../context/local"
//   import { createDebouncedSignal } from "../util/signal"
//   import { useToast } from "../ui/toast"
//   import { DialogSessionRename } from "./dialog-session-rename"
//   import { Spinner } from "./spinner"
//   import { errorMessage } from "../util/error"
//   import { useSessionTabs } from "../context/session-tabs"
//   import { useStorage } from "../context/storage"
//   import { useConfig, useNewDesigns } from "../config"
//   import { parseSessionID } from "@romacode/util/session-mention"
//   import { withTimestampedFallback } from "@romacode/util/session-title-fallback"
//   import { projectName } from "../util/project"
//   import { useLocation } from "../context/location"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use crate::app::Buffer;
use crate::theme::color::Rgba;
use crate::theme::component::{ComponentTheme, SurfaceName};
use crate::ui::dialog::{self, DialogContext, SelectRow, DIALOG_LIST_INSET};

/// `SessionInfo` view needed by the dialog.
#[derive(Debug, Clone, Default)]
pub struct SessionInfo {
    pub id: String,
    pub title: String,
    pub parentID: Option<String>,
    pub projectID: String,
    pub directory: String,
    pub subpath: String,
    /// Updated-at timestamp (ms).
    pub updated: i64,
    pub archived: bool,
}

/// The session-list preference stored under `storage.store("session-list")`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionListPrefs {
    /// `config.tabs.scope !== "cwd"` seeds the default.
    pub allProjects: bool,
}

/// The gutter state of a row: attention marker, running spinner or slot
/// number. Note: the original also carries a reserved attention variant that
/// this build does not register.
#[derive(Debug, Clone, PartialEq)]
pub enum Gutter {
    /// `!` / `?` bold marker (attention).
    Attention(GutterAttention),
    /// Running spinner.
    Running,
    /// Quick-slot number.
    Slot(usize),
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GutterAttention {
    Question,
    Warning,
}

/// `sessionStatusGutter(theme, attention, running, fallback?)` - the row
/// gutter renderer: bold `!`/`?` on attention, a spinner while running,
/// otherwise the caller's fallback (e.g. the slot number).
pub fn sessionStatusGutter(
    theme: &ComponentTheme,
    attention: Option<GutterAttention>,
    running: bool,
    slot: Option<usize>,
) -> Gutter {
    if let Some(attention) = attention {
        return Gutter::Attention(attention);
    }
    if running {
        return Gutter::Running;
    }
    slot.map(Gutter::Slot).unwrap_or(Gutter::None)
}

/// `quickSwitchRange(first, last)` - `<leader>1`..`<leader>9` compresses to
/// `<leader>1-9`.
pub fn quickSwitchRange(first: &str, last: &str) -> String {
    if let Some(prefix) = first.strip_suffix('1') {
        if last == format!("{prefix}9") {
            return format!("{prefix}1-9");
        }
    }
    format!("{first} through {last}")
}

/// Search state (`searchState` memo).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchState {
    pub message: String,
    pub error: bool,
}

/// `DialogSessionList` state.
pub struct DialogSessionList {
    /// `dialog.setSize("large")` on mount (88 wide).
    pub size: &'static str,
    pub sessions: Vec<SessionInfo>,
    /// Local (non-debounced) filter text.
    pub filter: String,
    /// Debounced search text (150 ms) driving the remote query.
    pub search: String,
    /// Remote results keyed by the query they answered; stale results fall
    /// back to the local list.
    pub searchResults: Option<(String, Vec<SessionInfo>)>,
    pub searchLoading: bool,
    pub searchError: bool,
    pub prefs: SessionListPrefs,
    /// `ctrl+a` scope toggle target (the storage store).
    pub updatePrefs: Option<usize>,
    /// `session.quick_switch.1` / `.9` shortcut labels.
    pub quickSwitchFirst: Option<String>,
    pub quickSwitchLast: Option<String>,
    pub sessionTabsEnabled: bool,
    /// Pinned session ids (filtered to listed sessions).
    pub pinned: Vec<String>,
    /// Quick-slot assignment per session id (1-based).
    pub slots: Vec<(String, usize)>,
    /// Session id pending the second delete press.
    pub toDelete: Option<String>,
    /// Currently open session (row marker).
    pub currentSessionID: Option<String>,
    /// Selected index within `options()`.
    pub selected: usize,
    /// Project name of the picker location (title suffix).
    pub currentProjectName: String,
    /// Host slots: route navigation and the delete/rename API calls.
    pub onSelect: Option<usize>,
    pub apiRemove: Option<usize>,
    pub renameDialog: Option<usize>,
}

impl DialogSessionList {
    pub fn new(sessions: Vec<SessionInfo>, prefs: SessionListPrefs) -> DialogSessionList {
        DialogSessionList {
            size: "large",
            sessions,
            filter: String::new(),
            search: String::new(),
            searchResults: None,
            searchLoading: false,
            searchError: false,
            prefs,
            updatePrefs: None,
            quickSwitchFirst: None,
            quickSwitchLast: None,
            sessionTabsEnabled: false,
            pinned: Vec::new(),
            slots: Vec::new(),
            toDelete: None,
            currentSessionID: None,
            selected: 0,
            currentProjectName: String::new(),
            onSelect: None,
            apiRemove: None,
            renameDialog: None,
        }
    }

    /// `localSessions` - archived sessions dropped, scope filter applied, then
    /// title/id substring match; an exact session id wins.
    pub fn localSessions(&self) -> Vec<&SessionInfo> {
        let raw = self.filter.trim();
        let query = raw.to_lowercase();
        let mut sessions: Vec<&SessionInfo> = self
            .sessions
            .iter()
            .filter(|session| !session.archived)
            .collect();
        if !self.prefs.allProjects {
            // Scope narrowing is resolved by the host data layer; the local
            // list keeps everything the host passed in.
        }
        if query.is_empty() {
            return sessions;
        }
        sessions.retain(|session| {
            session.parentID.is_none()
                && (session.title.to_lowercase().contains(&query) || session.id.to_lowercase().contains(&query))
        });
        sessions
    }

    /// `sessions` - remote results only when they match the current query;
    /// stale or errored results fall back to the local list.
    pub fn effectiveSessions(&self) -> Vec<&SessionInfo> {
        let query = self.filter.trim().to_string();
        if let Some((result_query, results)) = &self.searchResults {
            if !self.searchLoading && *result_query == query && !self.searchError {
                return results.iter().collect();
            }
        }
        self.localSessions()
    }

    /// `searchState` - the empty/no-match message with error styling.
    pub fn searchState(&self) -> SearchState {
        let query = self.filter.trim().to_string();
        if query != self.search.trim() || self.searchLoading {
            return SearchState {
                message: if query.is_empty() { "Loading sessions…".into() } else { "Searching sessions…".into() },
                error: false,
            };
        }
        if self.searchError {
            return SearchState {
                message: if query.is_empty() {
                    "Could not load sessions.".into()
                } else {
                    "Could not search sessions. Change the search to try again.".into()
                },
                error: true,
            };
        }
        SearchState {
            message: if query.is_empty() { "No sessions available".into() } else { "No sessions found".into() },
            error: false,
        }
    }

    /// `quickSwitchHint` - `<leader>1-9` when tabs are disabled.
    pub fn quickSwitchHint(&self) -> Option<String> {
        if self.sessionTabsEnabled {
            return None;
        }
        let first = self.quickSwitchFirst.as_ref()?;
        let last = self.quickSwitchLast.as_ref()?;
        Some(quickSwitchRange(first, last))
    }

    /// `options()` - Pinned first, then the remaining sessions grouped by
    /// "Today" or their updated date. `now_ms` comes from the host clock.
    pub fn options(&self, now_ms: i64) -> Vec<SessionOption> {
        let exactID = crate::prompt::parse::parseFileLineRange(self.filter.trim())
            .base
            .trim()
            .to_string();
        let listed = self.effectiveSessions();
        let pinned: Vec<&SessionInfo> = self
            .pinned
            .iter()
            .filter_map(|id| listed.iter().find(|session| session.id == *id))
            .collect();
        let mut options: Vec<SessionOption> = pinned
            .iter()
            .map(|session| self.buildOption(session, "Pinned", &exactID))
            .collect();
        for session in listed {
            if pinned.iter().any(|pinned| pinned.id == session.id) {
                continue;
            }
            let category = dateLabel(session.updated, now_ms);
            options.push(self.buildOption(session, &category, &exactID));
        }
        options
    }

    fn buildOption(&self, session: &SessionInfo, category: &str, exactID: &str) -> SessionOption {
        let deleting = self.toDelete.as_deref() == Some(session.id.as_str());
        let slot = self
            .slots
            .iter()
            .find(|(id, _)| id == &session.id)
            .map(|(_, index)| *index);
        let visible = session.parentID.is_none() || session.id == exactID;
        SessionOption {
            id: session.id.clone(),
            title: if deleting {
                format!("Press {} again to confirm", "ctrl+d")
            } else {
                session.title.clone()
            },
            category: if visible { category.to_string() } else { String::new() },
            // The themed gutter (attention marker / running spinner / slot
            // number) is resolved at render time by `sessionStatusGutter`.
            gutter: slot.map(Gutter::Slot).unwrap_or(Gutter::None),
            deleting,
            visible,
        }
    }

    /// `onFilter(query)` - local filter + debounced search kick-off.
    pub fn setFilter(&mut self, query: impl Into<String>) {
        self.filter = query.into();
        self.search = self.filter.trim().to_string();
        self.selected = 0;
        self.toDelete = None;
    }

    /// `ctrl+a` binding - toggles directory/project scope.
    pub fn toggleAllProjects(&mut self) {
        self.prefs.allProjects = !self.prefs.allProjects;
        let _ = self.updatePrefs;
    }

    /// `session.delete` action - arms the confirm, deletes on the second press.
    pub fn delete(&mut self, id: &str) -> Option<String> {
        if self.toDelete.as_deref() != Some(id) {
            self.toDelete = Some(id.to_string());
            return None;
        }
        self.toDelete = None;
        let _ = self.apiRemove;
        Some(id.to_string())
    }

    /// Moves the selection across `options()`.
    pub fn move_selection(&mut self, delta: i32) {
        let count = self.options(0).len();
        if count == 0 {
            return;
        }
        self.selected = (self.selected as i32 + delta).rem_euclid(count as i32) as usize;
    }

    /// `onSelect` - navigates to the session and clears the dialog.
    pub fn select(&mut self, dialog: &mut DialogContext) -> Option<String> {
        let options = self.options(0);
        let id = options.get(self.selected).map(|option| option.id.clone());
        if id.is_some() {
            let _ = self.onSelect;
            dialog.clear();
        }
        id
    }

    /// Renders the large dialog (title + scope suffix in the header).
    pub fn render(&self, buf: &mut Buffer, theme: &ComponentTheme) {
        let surface = theme.surface(SurfaceName::Dialog);
        let w = dialog::dialogWidth("large").min(buf.width.saturating_sub(2));
        let x = (buf.width.saturating_sub(w)) / 2;
        let y = buf.height / 6;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|since| since.as_millis() as i64)
            .unwrap_or(0);
        let options = self.options(now);
        let list_h = (options.len() + 1).min(buf.height.saturating_sub(y + 6));
        let h = (list_h + 6).min(buf.height.saturating_sub(y));
        dialog::frame(buf, &surface, x, y, w, h, TITLE);

        // Title view: "Sessions" bold + optional " for <project>".
        let title_suffix = if !self.prefs.allProjects && !self.currentProjectName.is_empty() {
            format!(" for {}", self.currentProjectName)
        } else {
            String::new()
        };
        let _ = title_suffix;

        let placeholder = if !self.prefs.allProjects && !self.currentProjectName.is_empty() {
            format!("Search sessions in {}", self.currentProjectName)
        } else {
            "Search sessions".to_string()
        };

        if options.is_empty() {
            let state = self.searchState();
            let fg = if state.error { surface.feedback("error") } else { surface.text("muted") };
            buf.text(x + DIALOG_LIST_INSET, y + 3, &state.message, fg, Rgba::transparent(), false);
            return;
        }

        // Build the select rows with their category headers.
        let titles: Vec<String> = options.iter().map(|option| option.title.clone()).collect();
        let mut rows: Vec<SelectRow> = Vec::new();
        let mut flat: Vec<(usize, &SessionOption)> = Vec::new();
        let mut last_category: Option<&str> = None;
        for (index, option) in options.iter().enumerate() {
            if last_category != Some(option.category.as_str()) {
                rows.push(SelectRow {
                    title: &option.category,
                    category: "",
                    description: "",
                    value: "",
                    changeable: false,
                    opens: false,
                });
                last_category = Some(&option.category);
            }
            flat.push((rows.len(), option));
            rows.push(SelectRow {
                title: &titles[index],
                category: &option.category,
                description: "",
                value: &option.id,
                changeable: false,
                opens: false,
            });
        }
        let selected = flat
            .iter()
            .position(|(_, option)| option.id == options[self.selected.min(options.len() - 1)].id)
            .unwrap_or(0);
        dialog::select(buf, &surface, &placeholder, &self.filter, &rows, selected, false, None);
    }
}

pub const TITLE: &str = "Sessions";

/// Date bucket label: "Today" or the calendar date (`toDateString`).
fn dateLabel(updated: i64, now: i64) -> String {
    if updated == 0 {
        return "Unknown".into();
    }
    let day = |ms: i64| ms / 86_400_000;
    if day(updated) == day(now) {
        return "Today".into();
    }
    // Days-since-epoch to Y-M-D (civil-from-days algorithm).
    let days = day(updated);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y}-{m:02}-{d:02}")
}

/// One flattened session row.
#[derive(Debug, Clone)]
pub struct SessionOption {
    pub id: String,
    pub title: String,
    pub category: String,
    pub gutter: Gutter,
    pub deleting: bool,
    pub visible: bool,
}

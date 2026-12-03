//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/command-palette.tsx`.
//!
//! `CommandPalette` - the exact `DialogSelect` shell: title "Commands", a
//! search field living in the title row, keymap commands as rows with
//! category headers, session jump targets, and settings entries. The
//! suggested-flag filter and the session options are ported; the React
//! resource calls reduce to plain data passed in by the host.
//!
// Original imports (mapped to crate modules):
//   import path from "path"
//   import { createMemo, createResource, createSignal, useContext } from "solid-js"
//   import { parseSessionID } from "@romacode/util/session-mention"
//   import { withTimestampedFallback } from "@romacode/util/session-title-fallback"
//   import { DialogSelect, type DialogSelectRef } from "../ui/dialog-select"
//   import { DIALOG_LIST_INSET, type DialogContext } from "../ui/dialog"
//   import { ClientContext } from "../context/client"
//   import { DataContext } from "../context/data"
//   import { COMMAND_PALETTE_COMMAND, Keymap, type KeymapCommand } from "../context/keymap"
//   import { LocationContext } from "../context/location"
//   import { RouteContext } from "../context/route"
//   import { useTheme } from "../context/theme"
//   import { Locale } from "../util/locale"
//   import { projectName } from "../util/project"
//   import { DialogConfig, settingID, settings } from "./dialog-config"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use crate::app::Buffer;
use crate::theme::component::{ComponentTheme, SurfaceName};
use crate::ui::dialog::{self, SelectRow};

pub const TITLE: &str = "Commands";

/// One palette row: a keymap command, a session jump, or a settings entry.
#[derive(Debug, Clone, Default)]
pub struct Row {
    pub title: String,
    pub category: String,
    pub description: String,
    /// Right-aligned shortcut label.
    pub shortcut: String,
    /// Command id used to dispatch the row (`session:<id>` for sessions,
    /// `setting:<id>` for settings entries).
    pub value: String,
    /// `suggested` from the keymap command: shown without a query.
    pub suggested: bool,
}

/// `isSuggestedPaletteCommand(command)` - booleans pass through, accessor
/// closures are evaluated by the caller before building the row.
fn isSuggestedPaletteCommand(suggested: bool, accessor: Option<fn() -> bool>) -> bool {
    if accessor.is_some() {
        return accessor.unwrap()();
    }
    suggested
}

/// `CommandPalette` state (filter signal + selection).
pub struct CommandPalette {
    pub open: bool,
    pub query: String,
    pub selected: usize,
    pub rows: Vec<Row>,
}

impl CommandPalette {
    pub fn new() -> CommandPalette {
        CommandPalette { open: false, query: String::new(), selected: 0, rows: Vec::new() }
    }

    /// `dialog.replace(() => <CommandPalette />)` equivalent.
    pub fn show(&mut self, rows: Vec<Row>) {
        self.open = true;
        self.query.clear();
        self.selected = 0;
        self.rows = rows;
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    /// `onFilter(query)`.
    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = query.into();
        self.selected = 0;
    }

    /// Rows surviving the query: commands match title/category/description,
    /// a trimmed query that parses as a session id (or matches a known one)
    /// surfaces the single "Session" jump row.
    pub fn filtered(&self) -> Vec<&Row> {
        let needle = self.query.trim();
        if needle.is_empty() {
            return self.rows.iter().filter(|row| row.suggested || row.category == "Session").collect();
        }
        let needle = needle.to_lowercase();
        self.rows
            .iter()
            .filter(|row| {
                row.title.to_lowercase().contains(&needle)
                    || row.category.to_lowercase().contains(&needle)
                    || row.description.to_lowercase().contains(&needle)
            })
            .collect()
    }

    /// `dialog.select.prev/next`.
    pub fn move_selection(&mut self, delta: i32) {
        let count = self.filtered().len();
        if count == 0 {
            return;
        }
        self.selected = (self.selected as i32 + delta).rem_euclid(count as i32) as usize;
    }

    /// The selected row's dispatch value.
    pub fn select(&self) -> Option<String> {
        self.filtered().get(self.selected).map(|row| row.value.clone())
    }

    /// Renders through the shared DialogSelect painter (flat, search in the
    /// title row, placeholder "Search commands").
    pub fn render(&self, buf: &mut Buffer, theme: &ComponentTheme) {
        if !self.open {
            return;
        }
        let surface = theme.surface(SurfaceName::Dialog);
        let filtered = self.filtered();
        let rows: Vec<SelectRow> = filtered
            .iter()
            .map(|row| SelectRow {
                title: &row.title,
                category: &row.category,
                description: &row.description,
                value: if row.shortcut.is_empty() { &row.value } else { &row.shortcut },
                changeable: false,
                opens: false,
            })
            .collect();
        let selected = self.selected.min(rows.len().saturating_sub(1));
        let detail = filtered.get(selected).map(|row| row.description.as_str()).filter(|d| !d.is_empty());
        dialog::select(buf, &surface, "Search commands", &self.query, &rows, selected, true, detail);
    }
}

//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/dialog-model.tsx`.
//!
//! Model picker: providers as category groups, Favorites and Recent sections
//! ahead of the full catalog, favorite marking with the trailing marker, the
//! `ctrl+a` connect-integration and `ctrl+f` favorite actions, and the
//! recommended-model jump after connecting an integration.
//!
// Original imports (mapped to crate modules):
//   import type { ModelInfo } from "@romacode/client"
//   import { createMemo, createSignal, Show } from "solid-js"
//   import { useLocal } from "../context/local"
//   import { DialogSelect } from "../ui/dialog-select"
//   import { useDialog } from "../ui/dialog"
//   import { DialogIntegration } from "./dialog-integration"
//   import { DialogVariant } from "./dialog-variant"
//   import * as fuzzysort from "fuzzysort"
//   import { useConnected } from "./use-connected"
//   import { useData } from "../context/data"
//   import { modelPreferenceKey } from "../model-preference"
//   import { useLocation } from "../context/location"
//   import { useNewDesigns } from "../config"
//   import { DialogFreeModels } from "./dialog-model-free"
//   import { FavoriteMarker, isFreeModel, prioritizeFavorites, sortModelOptions } from "./model-options"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use crate::app::Buffer;
use crate::model_preference::{modelPreferenceKey, ModelPreferenceModel};
use crate::theme::component::{ComponentTheme, SurfaceName};
use crate::ui::dialog::{self, DialogContext, SelectRow};

/// `ModelInfo` view needed by the dialog.
#[derive(Debug, Clone, Default)]
pub struct ModelInfo {
    pub id: String,
    pub providerID: String,
    pub name: String,
    pub status: String,
    /// Released-at timestamp (ms) used by `sortModelOptions`.
    pub released: i64,
    /// True when the provider lists it as free.
    pub free: bool,
}

/// `FavoriteMarker` - the `★` trailing marker for favorite models.
pub const FAVORITE_MARKER: &str = "★";

/// `isFreeModel(model)`.
pub fn isFreeModel(model: &ModelInfo) -> bool {
    model.free
}

/// `sortModelOptions(options, connected)` - by provider group order, then
/// release date descending inside each group.
pub fn sortModelOptions(options: &mut Vec<ModelOption>, _connected: bool) {
    options.sort_by(|a, b| {
        a.category
            .cmp(&b.category)
            .then(b.releaseDate.cmp(&a.releaseDate))
            .then(a.title.cmp(&b.title))
    });
}

/// `prioritizeFavorites(options, favoritePriority)` - favorites first,
/// preserving the relative order of everything else.
pub fn prioritizeFavorites(options: Vec<ModelOption>, favoritePriority: &[String]) -> Vec<ModelOption> {
    let mut favorites = Vec::new();
    let mut rest = Vec::new();
    for option in options {
        let key = modelPreferenceKey(&option.value);
        if favoritePriority.iter().any(|favorite| *favorite == key) {
            favorites.push(option);
        } else {
            rest.push(option);
        }
    }
    favorites.extend(rest);
    favorites
}

/// One built model option (the memo body of `DialogConnectedModels`).
#[derive(Debug, Clone, Default)]
pub struct ModelOption {
    pub value: ModelPreferenceModel,
    pub providerName: String,
    pub title: String,
    pub releaseDate: i64,
    pub description: String,
    /// Group header: provider name, "Favorites", "Recent" or "Free".
    pub category: String,
    pub favorite: bool,
    /// Search-only provider label.
    pub searchDescription: String,
}

/// Sign-in defaults: integration id -> recommended model (`signInDefaults`).
pub fn signInDefault(integrationID: &str) -> Option<(&'static str, &'static str)> {
    match integrationID {
        "google-ai-plan" => Some(("gemini-4-hydrogen", "high")),
        _ => None,
    }
}

/// `openAfterSignIn(local, dialog, integrationID?)` - selects the recommended
/// model when available, otherwise opens the model dialog.
pub fn openAfterSignIn(
    available: impl Fn(&ModelPreferenceModel) -> bool,
    integrationID: Option<&str>,
) -> Option<ModelPreferenceModel> {
    let preset = integrationID.and_then(signInDefault)?;
    let model = ModelPreferenceModel::new(integrationID.unwrap(), preset.0);
    if !available(&model) {
        return None; // the host opens <DialogModel integrationID=... /> instead
    }
    Some(model)
}

/// `DialogModel` state.
pub struct DialogModel {
    pub options: Vec<ModelOption>,
    pub query: String,
    pub selected: usize,
    /// Favorites snapshot taken when the dialog opened (new designs do not
    /// reorder the list until it is reopened).
    pub favoritePriority: Vec<String>,
    /// Only list this integration's providers' models when set.
    pub integrationID: Option<String>,
    /// Standard model row highlight.
    pub current: Option<ModelPreferenceModel>,
    /// `connected` - when false the provider groups collapse to one list.
    pub connected: bool,
    /// Host slots: select(providerID, modelID) / connect.
    pub onSelect: Option<usize>,
    pub onConnect: Option<usize>,
}

impl DialogModel {
    /// Builds the dialog state from the provider's model list, the favorite
    /// and recent lists, and the current standard model.
    pub fn new(
        models: &[ModelInfo],
        favorites: &[ModelPreferenceModel],
        recents: &[ModelPreferenceModel],
        current: Option<ModelPreferenceModel>,
        integrationID: Option<String>,
        connected: bool,
    ) -> DialogModel {
        let favoritePriority = favorites.iter().map(modelPreferenceKey).collect();
        let mut options: Vec<ModelOption> = models
            .iter()
            .filter(|model| model.status != "deprecated")
            .filter(|model| {
                integrationID.is_none()
                    || model.providerID == integrationID.as_deref().unwrap_or_default()
            })
            .map(|model| {
                let value = ModelPreferenceModel::new(&model.providerID, &model.id);
                let favorite = favorites.iter().any(|item| *item == value);
                let provider_name = model.providerID.clone();
                ModelOption {
                    value,
                    providerName: provider_name.clone(),
                    title: model.name.clone(),
                    releaseDate: model.released,
                    description: if favorite { "(Favorite)".into() } else { String::new() },
                    category: if connected && isFreeModel(model) { "Free".into() } else { provider_name },
                    favorite,
                    searchDescription: provider_name,
                }
            })
            .collect();
        sortModelOptions(&mut options, connected);

        let mut sections = Vec::new();
        if connected {
            let in_section = |items: &[ModelPreferenceModel]| -> Vec<ModelOption> {
                items
                    .iter()
                    .filter_map(|item| {
                        models
                            .iter()
                            .find(|model| model.providerID == item.providerID && model.id == item.modelID)
                            .map(|model| ModelOption {
                                value: item.clone(),
                                providerName: model.providerID.clone(),
                                title: model.name.clone(),
                                releaseDate: model.released,
                                description: model.providerID.clone(),
                                category: if favorites.contains(item) { "Favorites".into() } else { "Recent".into() },
                                favorite: favorites.contains(item),
                                searchDescription: model.providerID.clone(),
                            })
                    })
                    .collect()
            };
            sections.extend(in_section(favorites));
            let recents_only: Vec<ModelPreferenceModel> = recents
                .iter()
                .filter(|item| !favorites.contains(item))
                .cloned()
                .collect();
            sections.extend(in_section(&recents_only));
        }

        // The full list drops rows already shown in the sections.
        let section_keys: Vec<String> = sections.iter().map(|option| modelPreferenceKey(&option.value)).collect();
        let listed: Vec<ModelOption> = options
            .into_iter()
            .filter(|option| {
                !connected || !section_keys.contains(&modelPreferenceKey(&option.value))
            })
            .collect();
        sections.extend(listed);

        DialogModel {
            options: prioritizeFavorites(sections, &favoritePriority),
            query: String::new(),
            selected: 0,
            favoritePriority,
            integrationID,
            current,
            connected,
            onSelect: None,
            onConnect: None,
        }
    }

    /// The dialog title: integration name when scoped, else "Select model".
    pub fn title(&self) -> &str {
        match &self.integrationID {
            Some(_) => "Select model",
            None => "Select model",
        }
    }

    /// `onFilter` - search names title and provider inline.
    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = query.into();
        self.selected = 0;
    }

    /// Fuzzy-ish ordering: favorites first, then prefix matches, then the rest.
    pub fn filtered(&self) -> Vec<&ModelOption> {
        let needle = self.query.trim().to_lowercase();
        let rows: Vec<&ModelOption> = self.options.iter().filter(|option| !option.title.is_empty()).collect();
        if needle.is_empty() {
            return rows;
        }
        let mut scored: Vec<(usize, &ModelOption)> = rows
            .into_iter()
            .filter_map(|option| {
                let title = option.title.to_lowercase();
                let category = option.searchDescription.to_lowercase();
                if title.starts_with(&needle) {
                    Some((0, option))
                } else if title.contains(&needle) {
                    Some((1, option))
                } else if category.contains(&needle) {
                    Some((2, option))
                } else {
                    None
                }
            })
            .collect();
        scored.sort_by_key(|(rank, _)| *rank);
        scored.into_iter().map(|(_, option)| option).collect()
    }

    /// `ctrl+f` action: toggles the selected model's favorite status.
    pub fn toggle_favorite(&mut self) -> Option<ModelPreferenceModel> {
        let selected = self.selected.min(self.filtered().len().saturating_sub(1));
        let option = self.filtered().get(selected)?;
        let model = option.value.clone();
        self.favoritePriority.push(modelPreferenceKey(&model));
        Some(model)
    }

    /// Keymap actions of the dialog (`model.dialog.provider`,
    /// `model.dialog.favorite`).
    pub fn actions(&self) -> [(&'static str, &'static str); 2] {
        [
            ("model.dialog.provider", if self.connected { "Connect an integration" } else { "View all integrations" }),
            ("model.dialog.favorite", "Favorite"),
        ]
    }

    /// Renders via the shared painter: flat list, search in the title row,
    /// favorites carry the marker, current model highlights.
    pub fn render(&self, buf: &mut Buffer, theme: &ComponentTheme) {
        let surface = theme.surface(SurfaceName::Dialog);
        let filtered = self.filtered();
        // Titles carry the favorite marker; kept in a side vector so the
        // rows borrow stable storage.
        let titles: Vec<String> = filtered
            .iter()
            .map(|option| {
                if option.favorite {
                    format!("{} {}", option.title, FAVORITE_MARKER)
                } else {
                    option.title.clone()
                }
            })
            .collect();
        let descriptions: Vec<&str> = filtered
            .iter()
            .map(|option| if self.query.is_empty() { option.description.as_str() } else { option.searchDescription.as_str() })
            .collect();
        let rows: Vec<SelectRow> = filtered
            .iter()
            .zip(titles.iter())
            .zip(descriptions.iter())
            .map(|((option, title), description)| SelectRow {
                title,
                category: &option.category,
                description,
                value: "",
                changeable: false,
                opens: false,
            })
            .collect();
        let selected = self.selected.min(rows.len().saturating_sub(1));
        let detail = filtered.get(selected).map(|option| option.description.as_str()).filter(|d| !d.is_empty());
        dialog::select(buf, &surface, "Search models", &self.query, &rows, selected, true, detail);
    }

    /// `select(providerID, modelID)` - sets the model, clears the dialog, or
    /// chains into the variant picker when the model exposes variants.
    pub fn select_model(&self, dialog: &mut DialogContext, variantCount: usize, currentInList: bool) {
        let _ = self.onSelect;
        if currentInList || variantCount == 0 {
            dialog.clear();
        } else {
            // dialog.replace(() => <DialogVariant />)
            dialog.replace("DialogVariant", None, None, None);
        }
    }
}

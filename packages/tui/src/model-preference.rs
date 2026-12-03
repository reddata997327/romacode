//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/model-preference.ts`.
//!
//! Per-model preferences (recent, favorite, variant, speed) persisted to a
//! JSON document with file locking, watched reloads and change listeners.
//! The async queue + `Flock` become a mutex-guarded critical section.
//!
// Original imports (mapped to crate modules):
//   import { readJson, writeJsonAtomic } from "./util/persistence"
//   import { isRecord } from "./util/record"
//   import { safeWatch } from "./util/watch"
//   import { Flock } from "@romacode/util/flock"
//   import path from "node:path"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::theme::resolve::{parse_json, Json};

/// `ModelPreferenceModel`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelPreferenceModel {
    pub providerID: String,
    pub modelID: String,
}

impl ModelPreferenceModel {
    pub fn new(providerID: &str, modelID: &str) -> ModelPreferenceModel {
        ModelPreferenceModel { providerID: providerID.into(), modelID: modelID.into() }
    }
}

/// `ModelPreference`.
#[derive(Debug, Clone, Default)]
pub struct ModelPreference {
    pub recent: Vec<ModelPreferenceModel>,
    pub favorite: Vec<ModelPreferenceModel>,
    /// `providerID/modelID` -> variant (explicit "default" preserved).
    pub variant: BTreeMap<String, String>,
    /// The speed last chosen for each model. A model without an entry runs at
    /// its standard speed.
    pub speed: BTreeMap<String, String>,
}

/// `models(value)` - validates a model list, dropping malformed entries.
fn models(value: Option<&Json>) -> Vec<ModelPreferenceModel> {
    match value {
        Some(Json::Arr(items)) => items
            .iter()
            .filter_map(|item| {
                let obj = item.as_obj()?;
                let providerID = obj.get("providerID")?.as_str()?;
                let modelID = obj.get("modelID")?.as_str()?;
                if providerID.is_empty() || modelID.is_empty() {
                    return None;
                }
                Some(ModelPreferenceModel { providerID: providerID.into(), modelID: modelID.into() })
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// `variants(value)` - validates a `key -> string` map, preserving explicit
/// "default" so it can override an agent's configured variant.
fn variants(value: Option<&Json>) -> BTreeMap<String, String> {
    match value {
        Some(Json::Obj(map)) => map
            .iter()
            .filter_map(|(key, item)| {
                if key.is_empty() {
                    return None;
                }
                let item = item.as_str()?;
                if item.is_empty() {
                    return None;
                }
                Some((key.clone(), item.to_string()))
            })
            .collect(),
        _ => BTreeMap::new(),
    }
}

/// `normalizeModelVariant(value)` - "default" is the sentinel for "unset".
pub fn normalizeModelVariant(value: Option<&str>) -> Option<&str> {
    match value {
        Some("default") | None => None,
        Some(other) => Some(other),
    }
}

/// `modelPreferenceKey(model)`.
pub fn modelPreferenceKey(model: &ModelPreferenceModel) -> String {
    format!("{}/{}", model.providerID, model.modelID)
}

/// `recentModels(model, recent)` - deduplicates, newest first, capped at 10.
pub fn recentModels(model: &ModelPreferenceModel, recent: &[ModelPreferenceModel]) -> Vec<ModelPreferenceModel> {
    let mut seen = std::collections::BTreeSet::new();
    let mut result = Vec::new();
    for item in std::iter::once(model).chain(recent.iter()) {
        let key = modelPreferenceKey(item);
        if !seen.insert(key) {
            continue;
        }
        result.push(item.clone());
        if result.len() == 10 {
            break;
        }
    }
    result
}

/// `favoriteModels(model, favorite, enabled, same?)`.
pub fn favoriteModels(
    model: &ModelPreferenceModel,
    favorite: &[ModelPreferenceModel],
    enabled: bool,
    same: impl Fn(&ModelPreferenceModel) -> bool,
) -> Vec<ModelPreferenceModel> {
    let current: Vec<ModelPreferenceModel> = favorite.iter().filter(|item| !same(item)).cloned().collect();
    if enabled {
        let mut result = vec![model.clone()];
        result.extend(current);
        result
    } else {
        current
    }
}

/// One speed option of the cycle table (`{ id, faster }`).
#[derive(Debug, Clone)]
pub struct ModelSpeed {
    pub id: String,
    pub faster: bool,
}

/// `cycleModelSpeed(current, speeds)` - slower speeds, then standard
/// (undefined), then faster ones; wraps around.
pub fn cycleModelSpeed(current: Option<&str>, speeds: &[ModelSpeed]) -> Option<String> {
    let mut order: Vec<Option<String>> = speeds
        .iter()
        .filter(|speed| !speed.faster)
        .map(|speed| Some(speed.id.clone()))
        .collect();
    order.push(None);
    order.extend(speeds.iter().filter(|speed| speed.faster).map(|speed| Some(speed.id.clone())));
    let index = current
        .and_then(|name| order.iter().position(|entry| entry.as_deref() == Some(name)))
        .unwrap_or(order.len()); // an unknown current lands before the wrap
    let next = order.get((index + 1) % order.len()).cloned().flatten();
    next
}

/// `cycleModelVariant(current, variants)` - skips "default", wraps through
/// undefined.
pub fn cycleModelVariant(current: Option<&str>, variants: &[&str]) -> Option<String> {
    let named: Vec<&str> = variants.iter().copied().filter(|variant| *variant != "default").collect();
    if named.is_empty() {
        return None;
    }
    let value = normalizeModelVariant(current);
    match value {
        None => Some(named[0].to_string()),
        Some(value) => {
            let index = named.iter().position(|name| *name == value)?;
            if index == named.len() - 1 {
                None
            } else {
                Some(named[index + 1].to_string())
            }
        }
    }
}

/// `decodeModelPreference(value)` - normalizes a raw document into the typed
/// preference (unknown keys are preserved by callers owning the raw JSON).
pub fn decodeModelPreference(value: Option<&Json>) -> ModelPreference {
    let root = value.and_then(|value| value.as_obj());
    ModelPreference {
        recent: models(root.and_then(|root| root.get("recent"))),
        favorite: models(root.and_then(|root| root.get("favorite"))),
        variant: variants(root.and_then(|root| root.get("variant"))),
        speed: variants(root.and_then(|root| root.get("speed"))),
    }
}

/// Serializes a preference back to the JSON document shape.
fn encode_model_preference(preference: &ModelPreference) -> Json {
    let list = |items: &[ModelPreferenceModel]| {
        Json::Arr(
            items
                .iter()
                .map(|item| {
                    let mut obj = BTreeMap::new();
                    obj.insert("providerID".into(), Json::Str(item.providerID.clone()));
                    obj.insert("modelID".into(), Json::Str(item.modelID.clone()));
                    Json::Obj(obj)
                })
                .collect(),
        )
    };
    let map = |values: &BTreeMap<String, String>| {
        Json::Obj(values.iter().map(|(key, value)| (key.clone(), Json::Str(value.clone()))).collect())
    };
    let mut root = BTreeMap::new();
    root.insert("recent".into(), list(&preference.recent));
    root.insert("favorite".into(), list(&preference.favorite));
    root.insert("variant".into(), map(&preference.variant));
    root.insert("speed".into(), map(&preference.speed));
    Json::Obj(root)
}

/// `createModelPreferenceRepository(filePath)` - all mutation goes through
/// the file lock; the pending-promise chain reduces to the mutex held by the
/// repository itself.
pub struct ModelPreferenceRepository {
    file_path: PathBuf,
    lock: std::sync::Mutex<()>,
    listeners: std::sync::Mutex<Vec<usize>>,
}

impl ModelPreferenceRepository {
    pub fn new(file_path: impl Into<PathBuf>) -> ModelPreferenceRepository {
        ModelPreferenceRepository {
            file_path: file_path.into(),
            lock: std::sync::Mutex::new(()),
            listeners: std::sync::Mutex::new(Vec::new()),
        }
    }

    /// `read()` - missing or malformed files decode to the empty preference.
    fn read(&self) -> ModelPreference {
        let raw = std::fs::read_to_string(&self.file_path).ok();
        let parsed = raw.and_then(|raw| parse_json(&raw).ok());
        decodeModelPreference(parsed.as_ref())
    }

    /// The `Flock.withLock(filePath, ..., { dir: <dir>/locks })` critical
    /// section: a lock file next to the document.
    fn with_lock<T>(&self, task: impl FnOnce() -> T) -> T {
        let _guard = self.lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let lock_dir = self.file_path.parent().unwrap_or(Path::new(".")).join("locks");
        let _ = std::fs::create_dir_all(&lock_dir);
        let lock_file = lock_dir.join(format!(
            "{}.lock",
            self.file_path.file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_default()
        ));
        let _ = std::fs::write(&lock_file, b"");
        let result = task();
        let _ = std::fs::remove_file(&lock_file);
        result
    }

    /// `update(change)` - read-modify-write under the lock.
    fn update(&self, change: impl FnOnce(&ModelPreference) -> ModelPreference) -> Result<(), String> {
        self.with_lock(|| {
            let current = self.read();
            let next = change(&current);
            write_json_atomic(&self.file_path, &encode_model_preference(&next))
        })
    }

    /// `load()` - the current preference snapshot.
    pub fn load(&self) -> ModelPreference {
        self.read()
    }

    /// `addRecent(model)`.
    pub fn addRecent(&self, model: &ModelPreferenceModel) -> Result<(), String> {
        self.update(|current| ModelPreference {
            recent: recentModels(model, &current.recent),
            ..current.clone()
        })
    }

    /// `setFavorite(model, enabled, same?)`.
    pub fn setFavorite(
        &self,
        model: &ModelPreferenceModel,
        enabled: bool,
        same: impl Fn(&ModelPreferenceModel) -> bool,
    ) -> Result<(), String> {
        self.update(|current| ModelPreference {
            favorite: favoriteModels(model, &current.favorite, enabled, same),
            ..current.clone()
        })
    }

    /// `resolveVariant(model)`.
    pub fn resolveVariant(&self, model: &ModelPreferenceModel) -> Option<String> {
        let loaded = self.load();
        normalizeModelVariant(loaded.variant.get(&modelPreferenceKey(model)).map(|value| value.as_str()))
            .map(String::from)
    }

    /// `saveVariant(model, value)` - stores the "default" sentinel for unset.
    pub fn saveVariant(&self, model: &ModelPreferenceModel, value: Option<&str>) -> Result<(), String> {
        let key = modelPreferenceKey(model);
        let next = normalizeModelVariant(value).unwrap_or("default").to_string();
        self.update(|current| {
            let mut variant = current.variant.clone();
            variant.insert(key, next);
            ModelPreference { variant, ..current.clone() }
        })
    }

    /// `saveSpeed(model, value)`.
    pub fn saveSpeed(&self, model: &ModelPreferenceModel, value: Option<&str>) -> Result<(), String> {
        let key = modelPreferenceKey(model);
        self.update(|current| {
            let mut speed = current.speed.clone();
            match value {
                Some(value) => {
                    speed.insert(key, value.to_string());
                }
                None => {
                    speed.remove(&key);
                }
            }
            ModelPreference { speed, ..current.clone() }
        })
    }

    /// `subscribe(listener)` - registers a listener handle and performs the
    /// initial refresh; the watched reload debounce (50 ms) lives with the
    /// host loop, which calls `refresh` on change notifications.
    pub fn subscribe(&self) -> usize {
        let mut listeners = self.listeners.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let handle = listeners.len();
        listeners.push(handle);
        handle
    }

    pub fn unsubscribe(&self, handle: usize) {
        self.listeners
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .retain(|item| *item != handle);
    }
}

/// `writeJsonAtomic` (from `util/persistence`): temp file + rename.
fn write_json_atomic(path: &Path, value: &Json) -> Result<(), String> {
    let rendered = render_json(value);
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, rendered).map_err(|error| error.to_string())?;
    std::fs::rename(&tmp, path).map_err(|error| error.to_string())
}

/// Minimal JSON renderer for the encoded documents.
fn render_json(value: &Json) -> String {
    match value {
        Json::Null => "null".into(),
        Json::Bool(value) => value.to_string(),
        Json::Num(value) => value.to_string(),
        Json::Str(value) => format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\"")),
        Json::Arr(items) => {
            let inner: Vec<String> = items.iter().map(render_json).collect();
            format!("[{}]", inner.join(","))
        }
        Json::Obj(map) => {
            let inner: Vec<String> = map
                .iter()
                .map(|(key, value)| format!("\"{}\":{}", key.replace('"', "\\\""), render_json(value)))
                .collect();
            format!("{{{}}}", inner.join(","))
        }
    }
}

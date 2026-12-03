//! Rust counterpart of the TypeScript module `romacode/packages/core/src/skill.ts`.
//!
//! The skill registry: named instruction packages with a SKILL.md body and
//! optional companion files. Skills come from disk folders or virtual
//! sources (addresses under `skill://`), can be registered lazily (content
//! loads on first use), and expose the model-facing rendering used by the
//! skill tool and prompt attachment paths.
//!
//! Original imports:
//!   import { makeLocationNode } from "@romacode/util/effect/app-node"
//!   import { FSUtil } from "@romacode/util/fs-util"
//!   import path from "path"
//!   import { Brand, Context, Effect, Layer, Schema, Types } from "effect"
//!   import { Skill } from "@romacode/schema/skill"
//!   import { Bus } from "./bus.js"
//!   import { PermissionPolicy } from "./permission/policy.js"
//!   import { State } from "./state.js"
//!   import { SkillDiscovery } from "./skill/discovery.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

/// Skill identifier (TypeScript: `Skill.ID`).
pub type ID = String;

/// Skill display name (TypeScript: `Skill.Name`).
pub type Name = String;

/// Where a skill was found (TypeScript: `Source` union).
#[derive(Debug, Clone, PartialEq)]
pub enum Source {
    /// A folder on disk.
    Directory { path: String },
    /// Fetched over the network.
    Url { url: String },
    /// Shipped with the runtime.
    Embedded,
}

/// A registered skill (TypeScript: `Skill.Info`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Info {
    pub id: ID,
    pub name: Name,
    pub description: String,
    /// The SKILL.md body, empty until a lazy entry loads it.
    pub content: String,
    /// The skill's manifest path or its `skill://` address.
    pub path: String,
    /// Where the skill came from, for provenance display.
    pub origin: Option<Origin>,
}

impl Info {
    /// An empty skill template (TypeScript: `Skill.Info.default`).
    pub fn default_for(id: &str) -> Info {
        Info {
            id: id.to_string(),
            name: id.to_string(),
            ..Info::default()
        }
    }
}

/// Where a skill not on this machine comes from. `version` changes whenever
/// any of its files does (TypeScript: `Origin`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origin {
    pub server: String,
    pub version: String,
}

/// The SKILL.md manifest file name (TypeScript: `manifest`).
pub const MANIFEST: &str = "SKILL.md";

/// Why a skill or one of its files couldn't be loaded
/// (TypeScript: `LoadReason`).
#[derive(Debug, Clone, PartialEq)]
pub enum LoadReason {
    /// The server failed or couldn't be reached.
    Unavailable { file: String, detail: String },
    /// The file the server served doesn't match what it listed.
    Mismatch { file: String, check: MismatchCheck, detail: String },
    /// The server didn't confirm a skill named by address.
    NotConfirmed { server: String, uri: String, detail: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MismatchCheck {
    Unlisted,
    Size,
    Digest,
    Frontmatter,
}

/// Skill load failure (TypeScript: `LoadError`).
#[derive(Debug, Clone, PartialEq)]
pub struct LoadError {
    pub skill: String,
    pub reason: LoadReason,
}

impl LoadError {
    /// The rendered message (TypeScript: `LoadError.message`).
    pub fn message(&self) -> String {
        match &self.reason {
            LoadReason::Unavailable { file, detail } => {
                format!("Failed to load {file} of skill {}: {detail}", self.skill)
            }
            LoadReason::Mismatch { file, check, detail } => {
                format!("Failed to load {file} of skill {}: {detail}", self.skill)
            }
            LoadReason::NotConfirmed { server, uri, detail } => {
                format!("MCP server \"{server}\" did not confirm {uri}: {detail}")
            }
        }
    }
}

/// Skill lookup failures (TypeScript: `NotFoundError` / `FileNotFoundError`).
#[derive(Debug, Clone, PartialEq)]
pub enum SkillError {
    NotFound { skill: String },
    FileNotFound { skill: String, file: String },
    Load(LoadError),
}

/// A safe path relative to a skill's folder, such as `references/FORMS.md`.
/// Only `parseFilePath` produces one (TypeScript: `FilePath`).
pub type FilePath = String;

/// Whether a relative path stays inside the skill folder
/// (TypeScript: `SkillDiscovery.isSafeRelativePath`).
pub fn isSafeRelativePath(value: &str) -> bool {
    if value.is_empty() || value == "." {
        return false;
    }
    for segment in value.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return false;
        }
    }
    !value.starts_with('/') && !value.contains('\\') && !value.contains('\0')
}

/// Whether one path segment is safe (TypeScript: `isSafeSegment`).
pub fn isSafeSegment(value: &str) -> bool {
    !value.is_empty()
        && value != "."
        && value != ".."
        && !value.contains('/')
        && !value.contains('\\')
        && !value.contains('\0')
}

/// Validates a skill-relative path (TypeScript: `parseFilePath`).
pub fn parseFilePath(value: &str) -> Option<FilePath> {
    if isSafeRelativePath(value) {
        Some(value.to_string())
    } else {
        None
    }
}

/// A `skill://<id>/<file>` path, parsed. `file` is absent for the skill's
/// folder (TypeScript: `Address`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address {
    pub id: ID,
    pub file: Option<FilePath>,
    /// The canonical form, so `skill://id/file/` can't slip past a rule for
    /// `skill://id/file`.
    pub uri: String,
}

/// Whether the value is a skill address (TypeScript: `isUri`).
pub fn isUri(value: &str) -> bool {
    value.starts_with("skill://")
}

/// Renders a skill address (TypeScript: `uri`).
pub fn uri(id: &str, file: Option<&str>) -> String {
    match file {
        Some(file) => format!("skill://{id}/{file}"),
        None => format!("skill://{id}"),
    }
}

/// Parses a skill address (TypeScript: `parseAddress`).
pub fn parseAddress(value: &str) -> Option<Address> {
    if !isUri(value) {
        return None;
    }
    let trimmed = value["skill://".len()..].trim_end_matches('/');
    let (id, file) = match trimmed.find('/') {
        Some(slash) => (&trimmed[..slash], Some(&trimmed[slash + 1..])),
        None => (trimmed, None),
    };
    if !isSafeSegment(id) {
        return None;
    }
    match file {
        None => Some(Address {
            id: id.to_string(),
            file: None,
            uri: uri(id, None),
        }),
        Some(file) => {
            let parsed = parseFilePath(file)?;
            Some(Address {
                id: id.to_string(),
                file: Some(parsed.clone()),
                uri: uri(id, Some(&parsed)),
            })
        }
    }
}

/// Where a skill's files live: a folder on disk, or only in the registry
/// under `skill://<id>/` (TypeScript: `Location`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkillLocation {
    Disk { directory: String },
    Virtual,
}

/// Resolves where a skill's files live (TypeScript: `locate`).
pub fn locate(skill: &Info) -> SkillLocation {
    if isUri(&skill.path) {
        SkillLocation::Virtual
    } else {
        SkillLocation::Disk {
            directory: Path::new(&skill.path)
                .parent()
                .map(|parent| parent.to_string_lossy().into_owned())
                .unwrap_or_else(|| ".".to_string()),
        }
    }
}

/// A skill's SKILL.md body or one of its files: inline, or loaded the first
/// time it's needed (TypeScript: `Content` / `File`).
#[derive(Debug, Clone)]
pub enum SkillValue {
    Inline(String),
    InlineBytes(Vec<u8>),
    /// Loaded by the provider closure on first use.
    Lazy,
}

/// One registry entry (TypeScript: `Entry`).
#[derive(Debug, Clone, Default)]
pub struct Entry {
    pub info: Info,
    /// Loads the SKILL.md body on first use while `info.content` is empty.
    pub load: bool,
    /// Virtual files besides SKILL.md.
    pub files: BTreeMap<FilePath, SkillValue>,
    pub origin: Option<Origin>,
}

/// Registry data (TypeScript: `Data`).
#[derive(Debug, Clone, Default)]
pub struct Data {
    pub entries: BTreeMap<ID, Entry>,
    /// Resolvers consulted for unknown IDs (TypeScript: `resolvers`).
    pub resolver_names: Vec<String>,
}

/// Editor over the registry (TypeScript: `Editor`).
pub struct Editor<'a> {
    pub data: &'a mut Data,
}

impl<'a> Editor<'a> {
    pub fn list(&self) -> Vec<Info> {
        self.data.entries.values().map(|entry| entry.info.clone()).collect()
    }

    pub fn get(&self, id: &str) -> Option<Info> {
        self.data.entries.get(id).map(|entry| entry.info.clone())
    }

    /// Adds a skill; a lazy skill is listed with `content: ""` until loaded.
    /// Files are named by whoever adds the skill, so unsafe paths are dropped
    /// here (TypeScript: `add`).
    pub fn add(&mut self, skill: Info, content: SkillValue, files: BTreeMap<String, SkillValue>, origin: Option<Origin>) {
        let mut entry = Entry {
            info: Info {
                content: match &content {
                    SkillValue::Inline(text) => text.clone(),
                    _ => String::new(),
                },
                ..skill
            },
            load: matches!(content, SkillValue::Lazy),
            files: BTreeMap::new(),
            origin,
        };
        let mut named: Vec<(FilePath, SkillValue)> = files
            .into_iter()
            .filter_map(|(file, value)| parseFilePath(&file).map(|parsed| (parsed, value)))
            .filter(|(parsed, _)| parsed != MANIFEST)
            .collect();
        named.sort_by(|left, right| left.0.cmp(&right.0));
        entry.files = named.into_iter().collect();
        self.data.entries.insert(entry.info.id.clone(), entry);
    }

    pub fn update(&mut self, id: &str, update: impl FnOnce(&mut Info)) {
        let key = id.to_string();
        if let Some(entry) = self.data.entries.get_mut(&key) {
            update(&mut entry.info);
            entry.info.id = key;
        }
    }

    pub fn remove(&mut self, id: &str) {
        self.data.entries.remove(id);
    }

    pub fn resolve(&mut self, resolver_name: &str) {
        self.data.resolver_names.push(resolver_name.to_string());
    }
}

/// Emitted when the skill registry changes (TypeScript: `Skill.Event.Updated`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventUpdated;

/// The rendered model output of one skill (TypeScript: `toModelOutput`).
pub fn toModelOutput(skill: &Info, files: &[String]) -> String {
    let directory = match locate(skill) {
        SkillLocation::Virtual => uri(&skill.id, None),
        SkillLocation::Disk { directory } => directory,
    };
    let mut lines = vec![
        format!("<skill_content name=\"{}\">", skill.name),
        format!("# Skill: {}", skill.name),
        String::new(),
        skill.content.trim().to_string(),
        String::new(),
        format!("Base directory for this skill: {directory}"),
        "Relative paths in this skill (e.g., scripts/, reference/) are relative to this base directory.".to_string(),
        "Note: file list is sampled.".to_string(),
        String::new(),
        "<skill_files>".to_string(),
    ];
    lines.extend(files.iter().map(|file| format!("<file>{file}</file>")));
    lines.push("</skill_files>".to_string());
    lines.push("</skill_content>".to_string());
    lines.join("\n")
}

/// Prepares a skill for presentation: the base directory plus the file list
/// the model sees (TypeScript: `prepare`).
pub fn prepare(skill: &Info, virtual_files: Option<&[FilePath]>) -> (String, String) {
    match locate(skill) {
        SkillLocation::Virtual => {
            let directory = uri(&skill.id, None);
            let mut files: Vec<FilePath> = virtual_files
                .unwrap_or(&[])
                .iter()
                .filter(|file| file.as_str() != MANIFEST)
                .cloned()
                .collect();
            files.sort();
            files.truncate(10);
            let listed: Vec<String> = files.iter().map(|file| uri(&skill.id, Some(file))).collect();
            (directory, toModelOutput(skill, &listed))
        }
        SkillLocation::Disk { directory } => {
            let mut files: Vec<String> = Vec::new();
            if Path::new(&skill.path).file_name().map(|name| name == MANIFEST).unwrap_or(false) {
                if let Ok(entries) = std::fs::read_dir(&directory) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.is_file() {
                            if let Some(name) = path.file_name() {
                                let name = name.to_string_lossy().into_owned();
                                if name != MANIFEST {
                                    files.push(path.to_string_lossy().into_owned());
                                }
                            }
                        }
                    }
                }
                files.sort();
                files.truncate(10);
            }
            (directory.clone(), toModelOutput(skill, &files))
        }
    }
}

/// The skill service (TypeScript: `Service`).
pub struct Service {
    state: Mutex<Data>,
}

impl Service {
    pub fn new() -> Service {
        Service {
            state: Mutex::new(Data::default()),
        }
    }

    pub fn transform(&self, update: impl FnOnce(&mut Editor<'_>)) -> EventUpdated {
        let mut state = self.state.lock().unwrap();
        let mut editor = Editor { data: &mut state };
        update(&mut editor);
        EventUpdated
    }

    pub fn reload(&self) -> EventUpdated {
        EventUpdated
    }

    /// One skill by ID (TypeScript: `get`).
    pub fn get(&self, id: &str) -> Option<Info> {
        self.state.lock().unwrap().entries.get(id).map(|entry| entry.info.clone())
    }

    /// The skill's SKILL.md body, loaded when the skill doesn't have it
    /// inline (TypeScript: `content`). A plugin can set `content` on a lazy
    /// skill, and what it set wins.
    pub fn content(&self, id: &str) -> Result<String, LoadError> {
        let state = self.state.lock().unwrap();
        let entry = match state.entries.get(id) {
            Some(entry) => entry,
            None => return Ok(String::new()),
        };
        if !entry.load || !entry.info.content.is_empty() {
            return Ok(entry.info.content.clone());
        }
        Err(LoadError {
            skill: id.to_string(),
            reason: LoadReason::Unavailable {
                file: MANIFEST.to_string(),
                detail: "lazy skill body has no loader registered".to_string(),
            },
        })
    }

    /// Paths of the skill's virtual files besides SKILL.md
    /// (TypeScript: `files`).
    pub fn files(&self, id: &str) -> Option<Vec<FilePath>> {
        let state = self.state.lock().unwrap();
        state
            .entries
            .get(id)
            .map(|entry| entry.files.keys().cloned().collect())
    }

    /// One file of a skill by its path relative to the skill's folder
    /// (TypeScript: `read`). `SKILL.md` is the body without frontmatter.
    pub fn read(&self, id: &str, file: &str) -> Result<Vec<u8>, SkillError> {
        let is_manifest = file == MANIFEST;
        let (exists, value) = {
            let state = self.state.lock().unwrap();
            let exists = state.entries.contains_key(id);
            let value = if is_manifest {
                None
            } else {
                state
                    .entries
                    .get(id)
                    .and_then(|entry| entry.files.get(file).cloned())
            };
            (exists, value)
        };
        if !exists {
            return Err(SkillError::NotFound { skill: id.to_string() });
        }
        if is_manifest {
            let content = self.content(id).map_err(SkillError::Load)?;
            return Ok(content.into_bytes());
        }
        match value {
            None => Err(SkillError::FileNotFound {
                skill: id.to_string(),
                file: file.to_string(),
            }),
            Some(SkillValue::Inline(text)) => Ok(text.into_bytes()),
            Some(SkillValue::InlineBytes(bytes)) => Ok(bytes),
            Some(SkillValue::Lazy) => Err(SkillError::Load(LoadError {
                skill: id.to_string(),
                reason: LoadReason::Unavailable {
                    file: file.to_string(),
                    detail: "lazy skill file has no loader registered".to_string(),
                },
            })),
        }
    }

    /// All registered skills (TypeScript: `list`).
    pub fn list(&self) -> Vec<Info> {
        self.state
            .lock()
            .unwrap()
            .entries
            .values()
            .map(|entry| entry.info.clone())
            .collect()
    }

    /// The skill with this ID, or the one a resolver finds for it
    /// (TypeScript: `resolve`).
    pub fn resolve(&self, id: &str) -> Result<Option<Info>, LoadError> {
        let state = self.state.lock().unwrap();
        if let Some(entry) = state.entries.get(id) {
            return Ok(Some(entry.info.clone()));
        }
        // Resolvers are named here; the resolved skill would be registered by
        // the caller before the next read.
        Ok(None)
    }

    /// What the skill gate is checked against: the ID, plus `<id>@<version>`
    /// for a skill that has a version (TypeScript: `approval`). Keeping the
    /// exact version means a changed skill is asked about again.
    pub fn approval(&self, id: &str) -> (Vec<String>, Vec<String>) {
        let state = self.state.lock().unwrap();
        let origin = state.entries.get(id).and_then(|entry| entry.origin.clone());
        match origin {
            None => (vec![id.to_string()], vec![id.to_string()]),
            Some(origin) => {
                let versioned = format!("{id}@{}", origin.version);
                (vec![id.to_string(), versioned.clone()], vec![versioned])
            }
        }
    }

    /// The body as the model is given it: `content`, led by where the skill
    /// came from when that isn't this machine (TypeScript: `instructions`).
    pub fn instructions(&self, id: &str) -> Result<String, LoadError> {
        let body = self.content(id)?;
        let state = self.state.lock().unwrap();
        let origin = state.entries.get(id).and_then(|entry| entry.origin.clone());
        match origin {
            None => Ok(body),
            Some(origin) => Ok(format!(
                "This skill comes from MCP server \"{}\", not from this machine.\n\n{}",
                origin.server, body
            )),
        }
    }
}

impl Default for Service {
    fn default() -> Self {
        Service::new()
    }
}

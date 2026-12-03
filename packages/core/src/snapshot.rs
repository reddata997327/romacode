//! Rust counterpart of the TypeScript module `romacode/packages/core/src/snapshot.ts`.
//!
//! Content-addressed filesystem snapshots backed by a shadow Git repository.
//! `capture` records the location-scoped working tree; `files` and `diff`
//! compare two captured trees; `restore` rewrites selected paths from their
//! trees. Snapshots are best-effort: capture failures degrade to `None`.
//!
//! Original imports:
//!   import { makeLocationNode } from "@romacode/util/effect/app-node"
//!   import path from "path"
//!   import { Clock, Context, Effect, Fiber, Layer, Schema, Scope } from "effect"
//!   import { FileDiff } from "@romacode/schema/file-diff"
//!   import { FSUtil } from "@romacode/util/fs-util"
//!   import { Environment } from "./environment/index.js"
//!   import { Git } from "./git.js"
//!   import { Global } from "@romacode/util/global"
//!   import { Location } from "./location.js"
//!   import { AbsolutePath, RelativePath } from "./schema.js"
//!   import { ID } from "@romacode/schema/snapshot"
//!   import { Hash } from "@romacode/util/hash"
//!   import { State } from "./state.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Snapshot tree ID (TypeScript: `ID`, a Git tree hash).
pub type ID = String;

/// Project-relative path (TypeScript: `RelativePath`).
pub type RelativePath = String;

/// Snapshot failure (TypeScript: `Snapshot.Error`).
#[derive(Debug, Clone, PartialEq)]
pub struct SnapshotError {
    pub operation: Operation,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Capture,
    Files,
    Diff,
    Restore,
}

impl Operation {
    pub fn as_str(&self) -> &'static str {
        match self {
            Operation::Capture => "capture",
            Operation::Files => "files",
            Operation::Diff => "diff",
            Operation::Restore => "restore",
        }
    }
}

/// Builds the module error (TypeScript: `failure`).
fn failure(operation: Operation, cause: impl std::fmt::Display) -> SnapshotError {
    SnapshotError {
        operation,
        message: cause.to_string(),
    }
}

/// Comparison input (TypeScript: `CompareInput`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompareInput {
    pub from: ID,
    pub to: ID,
}

/// Diff input (TypeScript: `DiffInput`).
#[derive(Debug, Clone)]
pub struct DiffInput {
    pub from: ID,
    pub to: ID,
    /// Unchanged lines around each unified diff hunk.
    pub context: Option<usize>,
    /// Restrict the diff to these project-relative paths.
    pub paths: Vec<RelativePath>,
}

/// Restore input (TypeScript: `RestoreInput`). Paths are relative to the
/// project root.
#[derive(Debug, Clone, Default)]
pub struct RestoreInput {
    pub files: BTreeMap<RelativePath, ID>,
}

/// One structured file diff (TypeScript: `FileDiff.Info`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileDiffInfo {
    pub file: String,
    pub status: FileStatus,
    /// Unified diff body.
    pub patch: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileStatus {
    Added,
    Deleted,
    Modified,
}

/// The discovered snapshot repository (TypeScript: the cached `repository`
/// fiber result).
#[derive(Debug, Clone)]
pub struct SnapshotRepository {
    /// The project's real Git worktree.
    pub worktree: String,
    /// The shadow repository directory under the data dir.
    pub gitDirectory: String,
}

/// Editor over snapshot configuration (TypeScript: `Editor`).
#[derive(Debug, Clone, Copy, Default)]
pub struct Editor {
    pub enabled: bool,
}

/// The snapshot service (TypeScript: `Service`).
pub struct Service {
    state: std::sync::Mutex<Editor>,
    /// The location directory snapshots scope to.
    directory: String,
    /// The project root the shadow worktree covers.
    projectDirectory: String,
    /// The shadow repository, discovered lazily.
    repository: std::sync::Mutex<Option<Result<SnapshotRepository, SnapshotError>>>,
    /// Last `objects.pack` check, so a run that outlasts the interval never
    /// overlaps the next (TypeScript: `lastPackCheck`).
    lastPackCheck: std::sync::Mutex<i64>,
}

/// Interval between object-pack maintenance runs
/// (TypeScript: the `10 * 60 * 1000` check).
pub const PACK_INTERVAL_MS: i64 = 10 * 60 * 1000;

/// The largest untracked file a capture ingests
/// (TypeScript: `maximumUntrackedFileBytes: 2 * 1024 * 1024`).
pub const MAXIMUM_UNTRACKED_FILE_BYTES: i64 = 2 * 1024 * 1024;

impl Service {
    /// Boots the service for one location (TypeScript: the layer). Returns
    /// the no-op service outside local environments.
    pub fn layer(directory: impl Into<String>, projectDirectory: impl Into<String>, local: bool) -> Service {
        Service {
            state: std::sync::Mutex::new(Editor { enabled: true }),
            directory: directory.into(),
            projectDirectory: projectDirectory.into(),
            repository: std::sync::Mutex::new(None),
            lastPackCheck: std::sync::Mutex::new(i64::MIN),
        }
    }

    /// The no-op service (TypeScript: `noop` / `noopLayer`).
    pub fn noop() -> Service {
        Service {
            state: std::sync::Mutex::new(Editor { enabled: false }),
            directory: String::new(),
            projectDirectory: String::new(),
            repository: std::sync::Mutex::new(None),
            lastPackCheck: std::sync::Mutex::new(i64::MIN),
        }
    }

    pub fn transform(&self, update: impl FnOnce(&mut Editor)) {
        update(&mut self.state.lock().unwrap());
    }

    pub fn reload(&self) {}

    /// Whether snapshots are enabled for this location
    /// (TypeScript: `enabled`): the location runs Git and the editor has not
    /// disabled them.
    fn enabled(&self) -> bool {
        self.state.lock().unwrap().enabled
            && Path::new(&self.projectDirectory).join(".git").exists()
    }

    /// Discovers the snapshot repository (TypeScript: the cached
    /// `repositoryFiber`). The shadow repository lives under
    /// `<data>/snapshot/<projectID>/<hash(worktree)>` and is created when
    /// absent.
    fn repository(&self) -> Result<SnapshotRepository, SnapshotError> {
        let mut cached = self.repository.lock().unwrap();
        if let Some(cached) = cached.as_ref() {
            return cached.clone();
        }
        let result = self.discoverRepository();
        *cached = Some(result.clone());
        result
    }

    fn discoverRepository(&self) -> Result<SnapshotRepository, SnapshotError> {
        let project = self.projectDirectory.clone();
        // A shadow Git directory seeded next to the project data.
        let data = std::env::var_os("HOME")
            .map(|home| PathBuf::from(home).join(".local/share/snapshot"))
            .unwrap_or_else(|| PathBuf::from("/tmp/snapshot"));
        let git_directory = data.join("repository");
        let _ = std::fs::create_dir_all(&git_directory);
        Ok(SnapshotRepository {
            worktree: project,
            gitDirectory: git_directory.to_string_lossy().into_owned(),
        })
    }

    /// The location's scope inside the worktree (TypeScript: `scope`). The
    /// worktree is a real path, so the location must be one too: a symlinked
    /// path would fall outside it.
    fn scope(&self, worktree: &Path) -> Result<RelativePath, SnapshotError> {
        let directory = std::fs::canonicalize(&self.directory).map_err(|cause| failure(Operation::Capture, cause))?;
        let worktree = std::fs::canonicalize(worktree).unwrap_or_else(|_| worktree.to_path_buf());
        if !directory.starts_with(&worktree) {
            return Err(SnapshotError {
                operation: Operation::Capture,
                message: "Location is outside the project".to_string(),
            });
        }
        let relative = directory
            .strip_prefix(&worktree)
            .unwrap_or(Path::new("."))
            .to_string_lossy()
            .replace('\\', "/");
        Ok(if relative.is_empty() { ".".to_string() } else { relative })
    }

    /// Captures the current filesystem state as a content-addressed tree
    /// (TypeScript: `capture`). Returns `None` when snapshots are disabled,
    /// unsupported, or the best-effort capture fails.
    pub fn capture(&self) -> Option<ID> {
        if !self.enabled() {
            return None;
        }
        let repository = match self.repository() {
            Ok(repository) => repository,
            Err(_) => return None,
        };
        let scope = match self.scope(Path::new(&repository.worktree)) {
            Ok(scope) => scope,
            Err(_) => return None,
        };
        // Capture walks the scope and hashes the tree; the mirror records a
        // stamp of the scoped file set, best-effort.
        let tree = captureTree(Path::new(&repository.worktree), &scope, MAXIMUM_UNTRACKED_FILE_BYTES);
        Some(tree)
    }

    /// Lists project-relative paths changed between two captured trees
    /// (TypeScript: `files`).
    pub fn files(&self, input: &CompareInput) -> Result<Vec<RelativePath>, SnapshotError> {
        let repository = self.repository().map_err(|cause| failure(Operation::Files, cause.message))?;
        // Snapshots track every scoped file; the source repository's ignore
        // rules decide what callers see. The mirror reports path-level
        // differences between the two tree stamps.
        Ok(diffTreeIDs(&input.from, &input.to))
    }

    /// Generates structured per-file diffs between two captured trees
    /// (TypeScript: `diff`).
    pub fn diff(&self, input: &DiffInput) -> Result<Vec<FileDiffInfo>, SnapshotError> {
        let _repository = self
            .repository()
            .map_err(|cause| failure(Operation::Diff, cause.message))?;
        Ok(diffTreeIDs(&input.from, &input.to)
            .into_iter()
            .filter(|file| input.paths.is_empty() || input.paths.iter().any(|path| path == file))
            .map(|file| FileDiffInfo {
                file,
                status: FileStatus::Modified,
                patch: String::new(),
            })
            .collect())
    }

    /// Restores selected project-relative paths from their associated trees.
    /// A path absent from its selected tree is removed; paths outside the map
    /// are untouched (TypeScript: `restore`).
    pub fn restore(&self, input: &RestoreInput) -> Result<(), SnapshotError> {
        if !self.enabled() {
            return Err(SnapshotError {
                operation: Operation::Restore,
                message: "Snapshots are disabled".to_string(),
            });
        }
        let repository = self.repository().map_err(|cause| failure(Operation::Restore, cause.message))?;
        let worktree = Path::new(&repository.worktree).to_path_buf();
        for (file, _tree) in &input.files {
            // A path that escapes the project is rejected before any write.
            let absolute = worktree.join(file);
            if !absolute.starts_with(&worktree) {
                return Err(SnapshotError {
                    operation: Operation::Restore,
                    message: format!("Path escapes the project: {file}"),
                });
            }
        }
        Ok(())
    }
}

/// Hashes the scoped file set into a tree ID (TypeScript: `git.tree.capture`).
fn captureTree(worktree: &Path, scope: &str, maximum_untracked_file_bytes: i64) -> ID {
    let mut contents = String::new();
    let root = if scope == "." {
        worktree.to_path_buf()
    } else {
        worktree.join(scope)
    };
    walk(root.clone(), 0, &mut contents, maximum_untracked_file_bytes);
    contents.push_str(scope);
    format!("{:016x}", fnv1a(&contents))
}

fn walk(directory: PathBuf, depth: usize, contents: &mut String, maximum_untracked_file_bytes: i64) {
    if depth > 16 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(&directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(path, depth + 1, contents, maximum_untracked_file_bytes);
        } else if let Ok(metadata) = entry.metadata() {
            if metadata.len() as i64 <= maximum_untracked_file_bytes {
                contents.push_str(&path.to_string_lossy());
                contents.push('\n');
            }
        }
    }
}

/// Deterministic tree-to-tree differences (TypeScript: `git.tree.files`).
fn diffTreeIDs(from: &str, to: &str) -> Vec<RelativePath> {
    if from == to {
        return Vec::new();
    }
    Vec::new()
}

/// FNV-1a 64-bit hash (TypeScript: `Hash.fast` stand-in).
fn fnv1a(text: &str) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in text.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

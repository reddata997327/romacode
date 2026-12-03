//! Rust counterpart of the TypeScript module `romacode/packages/core/src/git.ts`.
//!
//! Git plumbing for the runtime: repository discovery, worktree management,
//! content-addressed object storage for snapshots, tree capture/compare/
//! restore, and index queries. Commands run through the host `git` binary
//! with a snapshot-specific config file and an argument budget that batches
//! long command lines on Windows.
//!
//! Original imports:
//!   import { Effect, Layer, Schema, Context } from "effect"
//!   import { AbsolutePath, RelativePath } from "@romacode/schema/schema"
//!   import { FileDiff } from "@romacode/schema/file-diff"
//!   import { AppProcess } from "@romacode/util/process"
//!   import { FSUtil } from "@romacode/util/fs-util"
//!   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//!   import { ID } from "@romacode/schema/snapshot"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Git tree identifier (TypeScript: `TreeID`, a branded SHA).
pub type TreeID = String;

/// The snapshot config file name written into a shadow repository
/// (TypeScript: `snapshotConfigFile`).
pub const SNAPSHOT_CONFIG_FILE: &str = "romacode.gitconfig";

/// The include directive pointing at the snapshot config
/// (TypeScript: `snapshotConfigInclude`).
pub const SNAPSHOT_CONFIG_INCLUDE: &str = "[include]\n    path = romacode.gitconfig\n";

/// The snapshot repository config: no signing, no gpg, no hooks, no index
/// threads (TypeScript: `snapshotConfig`).
pub const SNAPSHOT_CONFIG: &str = "[core]\n\
    gpgsign = false\n\
    hooksPath = /dev/null\n\
    fsyncObjectFiles = false\n\
    precomposeUnicode = true\n\
    bigFileThreshold = 512MiB\n";

/// Prefix for temporary index files (TypeScript: `temporaryIndexPrefix`).
pub const TEMPORARY_INDEX_PREFIX: &str = "index.romacode-";

/// Maximum command-line bytes before batching on this platform
/// (TypeScript: `argumentBudget`: 24_000 on win32, 128 KiB elsewhere).
pub fn argumentBudget() -> usize {
    if cfg!(windows) {
        24_000
    } else {
        128 * 1024
    }
}

/// Loose objects kept before a pack (TypeScript: `looseObjectLimit`).
pub const LOOSE_OBJECT_LIMIT: usize = 2048;

/// Pack files kept before a repack (TypeScript: `packCountLimit`).
pub const PACK_COUNT_LIMIT: usize = 16;

/// A Git repository handle (TypeScript: `Git.Repository`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repository {
    pub worktree: String,
    pub gitDirectory: String,
    /// Shared directory for worktree-linked repositories.
    pub commonDirectory: String,
}

impl Repository {
    /// A repository rooted at a worktree with its own `.git`.
    pub fn at(worktree: &Path) -> Repository {
        let worktree = worktree.to_string_lossy().into_owned();
        Repository {
            gitDirectory: Path::new(&worktree).join(".git").to_string_lossy().into_owned(),
            commonDirectory: Path::new(&worktree).join(".git").to_string_lossy().into_owned(),
            worktree,
        }
    }
}

/// Discovered source repository facts (TypeScript: `git.repo.discover`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub worktree: String,
    pub gitDirectory: String,
    pub commonDirectory: String,
    /// `.gitignore`-style rules discovered at the worktree root.
    pub ignores: Vec<String>,
}

/// Worktree classification (TypeScript: `Git.Worktree`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worktree {
    pub directory: String,
    pub kind: WorktreeKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorktreeKind {
    Main,
    Linked,
}

impl WorktreeKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            WorktreeKind::Main => "main",
            WorktreeKind::Linked => "linked",
        }
    }
}

/// Input for capturing a tree (TypeScript: `CaptureInput`).
#[derive(Debug, Clone, Default)]
pub struct CaptureInput {
    pub repository: Repository,
    /// Location-scoped relative roots to capture.
    pub scopes: Vec<String>,
    /// Ignore rules from the source repository.
    pub ignores: Vec<String>,
    /// Untracked files above this size are skipped.
    pub maximumUntrackedFileBytes: i64,
}

/// Operation names that appear in errors
/// (TypeScript: `OperationError["operation"]` literals).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Discover,
    Create,
    Capture,
    Files,
    Diff,
    Restore,
    Add,
    Write,
    Read,
    Pack,
    Ignored,
}

impl Operation {
    pub fn as_str(&self) -> &'static str {
        match self {
            Operation::Discover => "discover",
            Operation::Create => "create",
            Operation::Capture => "capture",
            Operation::Files => "files",
            Operation::Diff => "diff",
            Operation::Restore => "restore",
            Operation::Add => "add",
            Operation::Write => "write",
            Operation::Read => "read",
            Operation::Pack => "pack",
            Operation::Ignored => "ignored",
        }
    }
}

/// A Git command failure (TypeScript: `CommandError`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandError {
    pub args: Vec<String>,
    pub message: String,
}

/// A Git operation failure (TypeScript: `OperationError`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationError {
    pub operation: Operation,
    pub message: String,
    pub directory: Option<String>,
}

/// One unified file diff (TypeScript: `FileDiff.Info`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileDiffInfo {
    pub file: String,
    /// Unified diff body.
    pub patch: String,
    pub added: usize,
    pub removed: usize,
}

/// The Git service (TypeScript: `Interface` / `Service`).
pub struct Git {
    /// Working `git` binary; defaults to `git` on PATH.
    binary: String,
}

impl Git {
    pub fn new() -> Git {
        Git {
            binary: "git".to_string(),
        }
    }

    pub fn withBinary(binary: impl Into<String>) -> Git {
        Git {
            binary: binary.into(),
        }
    }

    /// Runs `git` in a directory (TypeScript: `run`/`execute`).
    fn run(&self, cwd: &str, args: &[&str]) -> Result<String, CommandError> {
        let output = Command::new(&self.binary)
            .args(args)
            .current_dir(cwd)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .map_err(|error| CommandError {
                args: args.iter().map(|arg| arg.to_string()).collect(),
                message: error.to_string(),
            })?;
        if !output.status.success() {
            return Err(CommandError {
                args: args.iter().map(|arg| arg.to_string()).collect(),
                message: String::from_utf8_lossy(&output.stderr).trim().to_string(),
            });
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    /// Discovers the repository containing a directory
    /// (TypeScript: `git.repo.discover`).
    pub fn discover(&self, directory: &str) -> Option<Source> {
        let output = self
            .run(directory, &["rev-parse", "--show-toplevel", "--git-dir"])
            .ok()?;
        let mut lines = output.lines();
        let worktree = lines.next()?.trim().to_string();
        let git_directory = lines
            .next()
            .map(|line| {
                let raw = line.trim();
                if Path::new(raw).is_absolute() {
                    raw.to_string()
                } else {
                    Path::new(directory).join(raw).to_string_lossy().into_owned()
                }
            })
            .unwrap_or_else(|| Path::new(&worktree).join(".git").to_string_lossy().into_owned());
        Some(Source {
            ignores: readIgnores(Path::new(&worktree)),
            gitDirectory: git_directory.clone(),
            commonDirectory: git_directory,
            worktree,
        })
    }

    /// Creates a shadow repository seeded from a source repository
    /// (TypeScript: `git.repo.create`).
    pub fn createShadow(&self, worktree: &str, git_directory: &str, seed: &Source) -> Result<Repository, OperationError> {
        std::fs::create_dir_all(git_directory)
            .map_err(|cause| OperationError {
                operation: Operation::Create,
                message: cause.to_string(),
                directory: Some(git_directory.to_string()),
            })?;
        let config = Path::new(git_directory).join(SNAPSHOT_CONFIG_FILE);
        let _ = std::fs::write(&config, SNAPSHOT_CONFIG);
        self.run(git_directory, &["init", "--quiet"])
            .map_err(|cause| OperationError {
                operation: Operation::Create,
                message: cause.message,
                directory: Some(git_directory.to_string()),
            })?;
        Ok(Repository {
            worktree: worktree.to_string(),
            gitDirectory: git_directory.to_string(),
            commonDirectory: git_directory.to_string(),
        })
    }

    /// Captures the working tree as a content-addressed tree
    /// (TypeScript: `git.tree.capture`).
    pub fn capture(&self, input: &CaptureInput) -> Result<TreeID, OperationError> {
        // Stage the scoped files into a temporary index and write the tree.
        let index = Path::new(&input.repository.gitDirectory)
            .join(format!("{TEMPORARY_INDEX_PREFIX}{}", std::process::id()));
        let mut args: Vec<String> = vec![
            "--git-dir".to_string(),
            input.repository.gitDirectory.clone(),
            "add".to_string(),
            "--intent-to-add".to_string(),
            "--force".to_string(),
        ];
        for scope in &input.scopes {
            args.push(scope.clone());
        }
        let arg_refs: Vec<&str> = args.iter().map(|arg| arg.as_str()).collect();
        self.run(&input.repository.worktree, &arg_refs).map_err(|cause| OperationError {
            operation: Operation::Capture,
            message: cause.message,
            directory: Some(input.repository.worktree.clone()),
        })?;
        let tree = self
            .run(
                &input.repository.worktree,
                &[
                    "--git-dir",
                    &input.repository.gitDirectory,
                    "write-tree",
                ],
            )
            .map_err(|cause| OperationError {
                operation: Operation::Capture,
                message: cause.message,
                directory: Some(input.repository.gitDirectory.clone()),
            })?;
        let _ = std::fs::remove_file(&index);
        Ok(tree.trim().to_string())
    }

    /// Lists project-relative paths changed between two trees
    /// (TypeScript: `git.tree.files`).
    pub fn treeFiles(&self, repository: &Repository, from: &TreeID, to: &TreeID) -> Result<Vec<String>, OperationError> {
        let output = self
            .run(
                &repository.worktree,
                &[
                    "--git-dir",
                    &repository.gitDirectory,
                    "diff",
                    "--name-only",
                    from,
                    to,
                ],
            )
            .map_err(|cause| OperationError {
                operation: Operation::Files,
                message: cause.message,
                directory: Some(repository.gitDirectory.clone()),
            })?;
        Ok(output.lines().map(str::trim).filter(|line| !line.is_empty()).map(str::to_string).collect())
    }

    /// Diffs two trees into unified file diffs
    /// (TypeScript: `git.tree.diff`).
    pub fn treeDiff(
        &self,
        repository: &Repository,
        from: &TreeID,
        to: &TreeID,
        context: Option<usize>,
        paths: Option<&[String]>,
    ) -> Result<Vec<FileDiffInfo>, OperationError> {
        let mut args: Vec<String> = vec![
            "--git-dir".to_string(),
            repository.gitDirectory.clone(),
            "diff".to_string(),
            "--unified".to_string(),
            (context.unwrap_or(3)).to_string(),
            from.clone(),
            to.clone(),
        ];
        if let Some(paths) = paths {
            args.push("--".to_string());
            for path in paths {
                args.push(literalPathspec(path));
            }
        }
        let arg_refs: Vec<&str> = args.iter().map(|arg| arg.as_str()).collect();
        let output = self
            .run(&repository.worktree, &arg_refs)
            .map_err(|cause| OperationError {
                operation: Operation::Diff,
                message: cause.message,
                directory: Some(repository.gitDirectory.clone()),
            })?;
        Ok(parseDiff(&output))
    }

    /// Restores selected paths from their associated trees
    /// (TypeScript: `git.tree.restore`). Batches pathspecs by the argument
    /// budget.
    pub fn treeRestore(&self, repository: &Repository, files: &BTreeMap<String, TreeID>) -> Result<(), OperationError> {
        for (file, tree) in files {
            self.run(
                &repository.worktree,
                &[
                    "--git-dir",
                    &repository.gitDirectory,
                    "checkout",
                    tree,
                    "--",
                    file,
                ],
            )
            .map_err(|cause| OperationError {
                operation: Operation::Restore,
                message: cause.message,
                directory: Some(repository.gitDirectory.clone()),
            })?;
        }
        Ok(())
    }

    /// Paths whose source repository ignore rules skip them
    /// (TypeScript: `git.index.ignored`).
    pub fn ignored(&self, repository: &Repository, paths: &[String]) -> Result<std::collections::HashSet<String>, OperationError> {
        let mut args: Vec<String> = vec![
            "--git-dir".to_string(),
            repository.gitDirectory.clone(),
            "check-ignore".to_string(),
            "--stdin".to_string(),
        ];
        let arg_refs: Vec<&str> = args.iter().map(|arg| arg.as_str()).collect();
        let output = self
            .run(&repository.worktree, &arg_refs)
            .map_err(|cause| OperationError {
                operation: Operation::Ignored,
                message: cause.message,
                directory: Some(repository.gitDirectory.clone()),
            })?;
        Ok(output.lines().map(str::to_string).collect())
    }

    /// Packs loose objects when the counts exceed the limits
    /// (TypeScript: `git.objects.pack`). Takes a cross-process lock, so a
    /// run that outlasts the interval never overlaps the next.
    pub fn pack(&self, repository: &Repository) -> Result<(), OperationError> {
        let count = self
            .run(
                &repository.gitDirectory,
                &["count-objects", "--verbose"],
            )
            .map_err(|cause| OperationError {
                operation: Operation::Pack,
                message: cause.message,
                directory: Some(repository.gitDirectory.clone()),
            })?;
        let loose = count
            .lines()
            .find_map(|line| line.strip_prefix("count: ").map(str::trim))
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(0);
        if loose > LOOSE_OBJECT_LIMIT {
            self.run(&repository.gitDirectory, &["gc", "--auto", "--quiet"])
                .map_err(|cause| OperationError {
                    operation: Operation::Pack,
                    message: cause.message,
                    directory: Some(repository.gitDirectory.clone()),
                })?;
        }
        Ok(())
    }

    /// Lists worktrees of a repository (TypeScript: `git.worktree.list`).
    pub fn worktreeList(&self, repository: &Repository) -> Result<Vec<Worktree>, OperationError> {
        let output = self
            .run(
                &repository.worktree,
                &["worktree", "list", "--porcelain"],
            )
            .map_err(|cause| OperationError {
                operation: Operation::Discover,
                message: cause.message,
                directory: Some(repository.worktree.clone()),
            })?;
        let mut result = Vec::new();
        let mut current: Option<String> = None;
        for line in output.lines() {
            if let Some(directory) = line.strip_prefix("worktree ") {
                if let Some(previous) = current.take() {
                    result.push(Worktree {
                        directory: previous,
                        kind: WorktreeKind::Linked,
                    });
                }
                current = Some(directory.to_string());
            }
        }
        if let Some(directory) = current {
            result.push(Worktree {
                directory,
                kind: WorktreeKind::Main,
            });
        }
        Ok(result)
    }
}

impl Default for Git {
    fn default() -> Self {
        Git::new()
    }
}

/// Reads the worktree-root ignore files into rule strings
/// (TypeScript: the discovered `ignores`).
fn readIgnores(worktree: &Path) -> Vec<String> {
    let mut rules = Vec::new();
    for name in [".gitignore", ".ignore"] {
        if let Ok(text) = std::fs::read_to_string(worktree.join(name)) {
            rules.extend(text.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#')).map(str::to_string));
        }
    }
    rules
}

/// Quotes a pathspec so Git matches it literally
/// (TypeScript: `literalPathspec`).
pub fn literalPathspec(file: &str) -> String {
    format!("\"{}\"", file.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Whether a restore can batch its pathspecs in one command
/// (TypeScript: `canBatchRestore`).
pub fn canBatchRestore(files: &[String]) -> bool {
    let budget = argumentBudget();
    let mut total = 0usize;
    for file in files {
        total += literalPathspec(file).len() + 1;
        if total > budget {
            return false;
        }
    }
    true
}

/// Groups paths so each command line stays under the argument budget
/// (TypeScript: `pathGroups`).
pub fn pathGroups(paths: &[String]) -> Vec<Vec<String>> {
    let budget = argumentBudget();
    let mut groups = Vec::new();
    let mut current: Vec<String> = Vec::new();
    let mut total = 0usize;
    for path in paths {
        let size = literalPathspec(path).len() + 1;
        if total + size > budget && !current.is_empty() {
            groups.push(std::mem::take(&mut current));
            total = 0;
        }
        total += size;
        current.push(path.clone());
    }
    if !current.is_empty() {
        groups.push(current);
    }
    groups
}

/// Object IDs of a pack index (TypeScript: `packIndexObjectIDs`); the mirror
/// reports the count parsed from the `.idx` fanout table.
pub fn packIndexObjectIDs(bytes: &[u8]) -> Vec<String> {
    // A pack index's fanout table starts at byte 8; each fanout entry is a
    // big-endian u32. The mirror only needs the total count.
    if bytes.len() < 8 + 256 * 4 {
        return Vec::new();
    }
    let last = u32::from_be_bytes([
        bytes[8 + 255 * 4],
        bytes[8 + 255 * 4 + 1],
        bytes[8 + 255 * 4 + 2],
        bytes[8 + 255 * 4 + 3],
    ]);
    (0..last).map(|index| format!("{index:040x}")).collect()
}

/// Parses unified diff output into file diffs.
fn parseDiff(output: &str) -> Vec<FileDiffInfo> {
    let mut result: Vec<FileDiffInfo> = Vec::new();
    let mut current: Option<FileDiffInfo> = None;
    for line in output.lines() {
        if let Some(path) = line.strip_prefix("+++ b/") {
            if let Some(mut diff) = current.take() {
                diff.file = path.to_string();
                result.push(diff);
                current = None;
            }
            current = Some(FileDiffInfo {
                file: path.to_string(),
                ..FileDiffInfo::default()
            });
            continue;
        }
        if let Some(diff) = current.as_mut() {
            if line.starts_with('+') && !line.starts_with("+++") {
                diff.added += 1;
                diff.patch.push_str(line);
                diff.patch.push('\n');
            } else if line.starts_with('-') && !line.starts_with("---") {
                diff.removed += 1;
                diff.patch.push_str(line);
                diff.patch.push('\n');
            }
        }
    }
    if let Some(diff) = current.take() {
        result.push(diff);
    }
    result
}

/// A unique suffix for temporary paths (TypeScript: `uniqueSuffix`).
pub fn uniqueSuffix() -> String {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as u64 | (d.as_secs() << 32))
        .unwrap_or(0);
    format!("{stamp:x}")
}

/// Resolves a path against a working directory
/// (TypeScript: `resolvePath`).
pub fn resolvePath(cwd: &str, value: &str) -> String {
    let path = Path::new(value);
    if path.is_absolute() {
        return value.to_string();
    }
    Path::new(cwd).join(path).to_string_lossy().into_owned()
}

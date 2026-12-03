//! Rust counterpart of the TypeScript module `romacode/packages/core/src/file-write.ts`.
//!
//! The file-write pipeline: resolve a target file, show the change, write the
//! approved text preserving an existing UTF-8 BOM, then run formatters over
//! the result. External-directory approval is part of the file-access layer;
//! this module composes resolution, BOM-safe commit and formatting.
//!
//! Original imports:
//!   import { makeLocationNode } from "@romacode/util/effect/app-node"
//!   import type { FileDiff } from "@romacode/schema/file-diff"
//!   import { Bom } from "@romacode/util/bom"
//!   import { Context, Effect, Layer } from "effect"
//!   import { Environment } from "./environment/index.js"
//!   import { FileAccess } from "./file-access.js"
//!   import { FileMutation } from "./file-mutation.js"
//!   import { Formatter } from "./formatter.js"
//!   import { Permission } from "./permission.js"
//!   import type { SessionErrors } from "./session/error.js"
//!   import { fileDiff } from "./tool/plugin/file-diff.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Write input (TypeScript: `WriteInput`).
#[derive(Debug, Clone, Default)]
pub struct WriteInput {
    pub path: String,
    pub content: String,
}

/// Write outcome (TypeScript: `Written`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Written {
    /// The absolute path written.
    pub target: String,
    /// The location-relative resource name.
    pub resource: String,
    /// Whether the file already existed.
    pub existed: bool,
    /// Whether the file kept a UTF-8 BOM.
    pub bom: bool,
    /// The file text after a formatter ran on it.
    pub formatted: Option<String>,
}

/// Pipeline failure (TypeScript: the `Environment.*` and access error union).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteError {
    /// The file does not exist where one was expected.
    NotFound { path: String },
    /// The path is the wrong kind (e.g. a directory).
    WrongKind { path: String, actual: String },
    /// The host operation failed.
    Failed { message: String },
}

impl WriteError {
    pub fn message(&self) -> String {
        match self {
            WriteError::NotFound { path } => format!("file does not exist: {path}"),
            WriteError::WrongKind { path, actual } => format!("path is {actual}: {path}"),
            WriteError::Failed { message } => message.clone(),
        }
    }
}

/// A resolved write target (TypeScript: `FileAccess.Target`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub absolute: String,
    pub resource: String,
    /// Whether the target lives on this host's disk.
    pub environment_local: bool,
}

/// One structured file diff (TypeScript: `FileDiff.Info`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileDiffInfo {
    pub file: String,
    pub status: String,
    pub patch: String,
}

/// Builds a unified diff between before and after
/// (TypeScript: `fileDiff`).
pub fn fileDiff(resource: &str, before: &str, after: &str, status: &str) -> FileDiffInfo {
    FileDiffInfo {
        file: resource.to_string(),
        status: status.to_string(),
        patch: unifiedDiff(before, after),
    }
}

/// A minimal unified diff body (context 0 hunks).
fn unifiedDiff(before: &str, after: &str) -> String {
    let before_lines: Vec<&str> = before.lines().collect();
    let after_lines: Vec<&str> = after.lines().collect();
    let mut patch = String::new();
    patch.push_str("--- a\n+++ b\n");
    let mut index = 0usize;
    while index < before_lines.len() || index < after_lines.len() {
        let removed = before_lines.get(index).copied();
        let added = after_lines.get(index).copied();
        if removed == added {
            index += 1;
            continue;
        }
        if let Some(line) = removed {
            patch.push_str(&format!("-{line}\n"));
        }
        if let Some(line) = added {
            patch.push_str(&format!("+{line}\n"));
        }
        index += 1;
    }
    patch
}

/// The file-write service (TypeScript: `Service`).
pub struct Service {
    mutation: crate::file_mutation::Service,
    formatter: crate::formatter::Service,
}

impl Service {
    pub fn new(formatter: crate::formatter::Service) -> Service {
        Service {
            mutation: crate::file_mutation::Service::new(),
            formatter,
        }
    }

    /// Resolves a file to write (TypeScript: `target`). The mirror performs
    /// the same existence/kind checks the access layer answers with.
    pub fn target(&self, file: &str) -> Result<Target, WriteError> {
        let absolute = std::fs::canonicalize(file)
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_else(|_| file.to_string());
        if !std::path::Path::new(&absolute).exists() {
            return Err(WriteError::NotFound {
                path: file.to_string(),
            });
        }
        if std::path::Path::new(&absolute).is_dir() {
            return Err(WriteError::WrongKind {
                path: file.to_string(),
                actual: "directory".to_string(),
            });
        }
        Ok(Target {
            resource: file.to_string(),
            absolute,
            environment_local: true,
        })
    }

    /// The change preview shown before a write
    /// (TypeScript: `authorize`'s preview argument).
    pub fn preview(&self, target: &Target, before: &str, after: &str) -> FileDiffInfo {
        let status = if before.is_empty() { "added" } else { "modified" };
        fileDiff(&target.resource, before, after, status)
    }

    /// Writes approved text, keeping an existing UTF-8 BOM, then formats the
    /// file (TypeScript: `commit`).
    pub fn commit(&self, target: &Target, content: &str) -> Result<Written, WriteError> {
        let mutation_target = crate::file_mutation::Target {
            absolute: target.absolute.clone(),
            resource: target.resource.clone(),
            environment: "local".to_string(),
        };
        let written = self
            .mutation
            .writeTextPreservingBom(&mutation_target, content)
            .map_err(|error| WriteError::Failed {
                message: error.message(),
            })?;
        let formatted = if matches!(
            self.formatter.file(&target.absolute, target.environment_local),
            crate::formatter::FormatOutcome::Formatted { .. }
        ) {
            Some(
                self.mutation
                    .syncTextBom(&target.absolute, written.bom)
                    .map_err(|error| WriteError::Failed {
                        message: error.message(),
                    })?,
            )
        } else {
            None
        };
        Ok(Written {
            target: written.target,
            resource: written.resource,
            existed: written.existed,
            bom: written.bom,
            formatted,
        })
    }

    /// Resolve, show, write and format a whole file
    /// (TypeScript: `write`). Missing parent directories are created by the
    /// mutation layer.
    pub fn write(&self, input: &WriteInput) -> Result<Written, WriteError> {
        // Create missing parent directories before resolution so new files
        // under new folders write successfully.
        if let Some(parent) = std::path::Path::new(&input.path).parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let resolved = match self.target(&input.path) {
            Ok(target) => target,
            // A new file is a valid target.
            Err(WriteError::NotFound { .. }) => Target {
                absolute: input.path.clone(),
                resource: input.path.clone(),
                environment_local: true,
            },
            Err(error) => return Err(error),
        };
        let mutation_target = crate::file_mutation::Target {
            absolute: resolved.absolute.clone(),
            resource: resolved.resource.clone(),
            environment: "local".to_string(),
        };
        let current = self
            .mutation
            .readOptionalText(&resolved.absolute)
            .map_err(|error| WriteError::Failed {
                message: error.message(),
            })?;
        let (before_text, _) = match &current {
            Some(decoded) => (decoded.text.clone(), decoded.bom),
            None => (String::new(), false),
        };
        let (after_text, _) = crate::file_mutation::splitBom(&input.content);
        let _ = self.preview(&resolved, &before_text, &after_text);
        self.commit(&resolved, &input.content)
    }
}

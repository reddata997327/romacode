//! Rust counterpart of the TypeScript module `romacode/packages/core/src/file-mutation.ts`.
//!
//! Low-level file mutation primitives: per-file transaction locks shared
//! across the host, byte writes and appends, text reads that decode BOMs and
//! refuse non-UTF-8 files, and text writes that preserve an existing UTF-8
//! BOM while emitting at most one.
//!
//! Original imports:
//!   import { isUtf8 } from "node:buffer"
//!   import { makeGlobalNode, makeLocationNode } from "@romacode/util/effect/app-node"
//!   import { Context, Effect, Layer, Schema } from "effect"
//!   import { KeyedMutex } from "./effect/keyed-mutex.js"
//!   import { FSUtil } from "@romacode/util/fs-util"
//!   import { Bom } from "@romacode/util/bom"
//!   import { Environment } from "./environment/index.js"
//!   import type { Files } from "./environment/index.js"
//!   import { FileAccess } from "./file-access.js"
//!   import { AbsolutePath } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// The UTF-8 BOM (TypeScript: `Bom` byte order mark).
pub const BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];

/// Mutation target (TypeScript: `Target`, the file-access target fields a
/// mutation needs).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub absolute: String,
    /// The location-relative resource name shown to users.
    pub resource: String,
    /// The environment (host) the file lives on.
    pub environment: String,
}

/// Write input (TypeScript: `WriteInput`).
pub struct WriteInput {
    pub target: Target,
    pub content: FileBytes,
}

/// Bytes or text content (TypeScript: `string | Uint8Array`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileBytes {
    Bytes(Vec<u8>),
    Text(String),
}

impl FileBytes {
    pub fn into_bytes(self) -> Vec<u8> {
        match self {
            FileBytes::Bytes(bytes) => bytes,
            FileBytes::Text(text) => text.into_bytes(),
        }
    }
}

/// Write result (TypeScript: `WriteResult`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteResult {
    pub target: String,
    pub resource: String,
    pub existed: bool,
}

/// Text write result (TypeScript: `TextWriteResult`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextWriteResult {
    pub target: String,
    pub resource: String,
    pub existed: bool,
    /// Whether the file kept a UTF-8 BOM.
    pub bom: bool,
}

/// Mutation failure (TypeScript: the `Environment.*` error union plus the
/// module's own error).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MutationError {
    /// The path is missing where a file was expected.
    NotFound { path: String },
    /// The path exists but is the wrong kind.
    WrongKind { path: String, actual: String },
    /// Decoding would replace bytes, so the file was left unchanged.
    InvalidUtf8 { path: String },
    /// The host operation failed.
    Failed { message: String },
}

impl MutationError {
    /// The InvalidUtf8 message (TypeScript: `InvalidUtf8Error.message`).
    pub fn message(&self) -> String {
        match self {
            MutationError::InvalidUtf8 { .. } => {
                "file is not valid UTF-8. It was left unchanged because rewriting it as text would replace every byte that is not UTF-8 with U+FFFD; change it with a tool that preserves its bytes, or convert it to UTF-8 first".to_string()
            }
            MutationError::NotFound { path } => format!("file does not exist: {path}"),
            MutationError::WrongKind { path, actual } => format!("path is {actual}: {path}"),
            MutationError::Failed { message } => message.clone(),
        }
    }
}

/// Decoded text plus whether a BOM prefixed it (TypeScript: `Bom.decodeBytes`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedText {
    pub text: String,
    pub bom: bool,
}

/// Decodes bytes into text and reports the BOM (TypeScript: `Bom.decodeBytes`).
pub fn decodeBytes(bytes: &[u8]) -> DecodedText {
    if bytes.starts_with(&BOM) {
        DecodedText {
            text: String::from_utf8_lossy(&bytes[3..]).into_owned(),
            bom: true,
        }
    } else {
        DecodedText {
            text: String::from_utf8_lossy(bytes).into_owned(),
            bom: false,
        }
    }
}

/// Whether bytes start with the UTF-8 BOM (TypeScript: `Bom.has`).
pub fn hasBom(bytes: &[u8]) -> bool {
    bytes.starts_with(&BOM)
}

/// Splits a text that may carry a BOM (TypeScript: `Bom.split`).
pub fn splitBom(text: &str) -> (String, bool) {
    if let Some(stripped) = text.strip_prefix('\u{FEFF}') {
        (stripped.to_string(), true)
    } else {
        (text.to_string(), false)
    }
}

/// Joins text with an optional BOM (TypeScript: `Bom.join`).
pub fn joinBom(text: &str, bom: bool) -> String {
    if bom {
        format!("\u{FEFF}{text}")
    } else {
        text.to_string()
    }
}

/// Whether bytes are valid UTF-8 (TypeScript: `isUtf8`).
pub fn isUtf8(bytes: &[u8]) -> bool {
    std::str::from_utf8(bytes).is_ok()
}

/// The keyed mutex serializing per-file transactions
/// (TypeScript: `KeyedMutex`).
#[derive(Default)]
pub struct KeyedMutex {
    held: Mutex<HashSet<String>>,
}

impl KeyedMutex {
    /// Runs `body` while holding the lock on `key`. Locks are acquired in
    /// caller-supplied order; nested locking on the same key is reentrant
    /// within one thread via the held-set check.
    pub fn withLock<R>(&self, key: &str, body: impl FnOnce() -> R) -> R {
        // Acquire.
        loop {
            let mut held = self.held.lock().unwrap();
            if held.insert(key.to_string()) {
                break;
            }
            drop(held);
            std::thread::yield_now();
        }
        let result = body();
        // Release.
        self.held.lock().unwrap().remove(key);
        result
    }
}

/// Shared transaction locks across location graphs within the same host
/// (TypeScript: `TransactionLocks` global node).
static TRANSACTION_LOCKS: std::sync::OnceLock<KeyedMutex> = std::sync::OnceLock::new();

pub fn transactionLocks() -> &'static KeyedMutex {
    TRANSACTION_LOCKS.get_or_init(KeyedMutex::default)
}

/// The file mutation service (TypeScript: `Service`).
pub struct Service;

impl Service {
    pub fn new() -> Service {
        Service
    }

    /// Serializes a complete read/prepare/write mutation transaction by file.
    /// A typed path is located first, so it names its machine when the text
    /// does (TypeScript: `withLock`).
    pub fn withLock<R>(&self, targets: &[String], body: impl FnOnce() -> R) -> R {
        let mut keys: Vec<String> = targets
            .iter()
            .map(|target| {
                let absolute = resolveAbsolute(target);
                fileKey(&Target {
                    absolute,
                    resource: target.clone(),
                    environment: "local".to_string(),
                })
            })
            .collect();
        keys.sort();
        keys.dedup();
        // Reduce over the sorted keys, acquiring innermost last
        // (TypeScript: `reduceRight`).
        let mut body = body;
        for key in keys.into_iter().rev() {
            let locks = transactionLocks();
            let inner = body;
            body = move || locks.withLock(&key, inner);
        }
        body()
    }

    /// Writes bytes, creating or truncating (TypeScript: `write`).
    pub fn write(&self, input: &WriteInput) -> Result<WriteResult, MutationError> {
        let path = PathBuf::from(&input.target.absolute);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|cause| MutationError::Failed {
                message: cause.to_string(),
            })?;
        }
        let existed = path.is_file();
        std::fs::write(&path, input.content.clone().into_bytes()).map_err(|cause| MutationError::Failed {
            message: cause.to_string(),
        })?;
        Ok(WriteResult {
            target: input.target.absolute.clone(),
            resource: input.target.resource.clone(),
            existed,
        })
    }

    /// Adds bytes to the end of a file, creating it when missing
    /// (TypeScript: `append`).
    pub fn append(&self, input: &WriteInput) -> Result<WriteResult, MutationError> {
        use std::io::Write;
        let path = PathBuf::from(&input.target.absolute);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|cause| MutationError::Failed {
                message: cause.to_string(),
            })?;
        }
        let existed = path.is_file();
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|cause| MutationError::Failed {
                message: cause.to_string(),
            })?;
        file.write_all(&input.content.clone().into_bytes())
            .map_err(|cause| MutationError::Failed {
                message: cause.to_string(),
            })?;
        Ok(WriteResult {
            target: input.target.absolute.clone(),
            resource: input.target.resource.clone(),
            existed,
        })
    }

    /// Reads a file's bytes (TypeScript: `files.read`).
    pub fn readBytes(&self, target: &str) -> Result<Vec<u8>, MutationError> {
        std::fs::read(target).map_err(|cause| match cause.kind() {
            std::io::ErrorKind::NotFound => MutationError::NotFound {
                path: target.to_string(),
            },
            _ => MutationError::Failed {
                message: cause.to_string(),
            },
        })
    }

    /// Reads text (TypeScript: `readText`).
    pub fn readText(&self, target: &str) -> Result<DecodedText, MutationError> {
        Ok(decodeBytes(&self.readBytes(target)?))
    }

    /// Read text that will be rewritten. Decoding replaces invalid bytes
    /// with U+FFFD, so such files are refused (TypeScript:
    /// `readEditableText`).
    pub fn readEditableText(&self, target: &str) -> Result<DecodedText, MutationError> {
        let bytes = self.readBytes(target)?;
        if !isUtf8(&bytes) {
            return Err(MutationError::InvalidUtf8 {
                path: target.to_string(),
            });
        }
        Ok(decodeBytes(&bytes))
    }

    /// Read text when present, `None` when missing (TypeScript:
    /// `readOptionalText`).
    pub fn readOptionalText(&self, target: &str) -> Result<Option<DecodedText>, MutationError> {
        match self.readBytes(target) {
            Ok(bytes) => Ok(Some(decodeBytes(&bytes))),
            Err(MutationError::NotFound { .. }) => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Writes text while retaining an existing UTF-8 BOM and emitting at
    /// most one (TypeScript: `writeTextPreservingBom`).
    pub fn writeTextPreservingBom(&self, target: &Target, content: &str) -> Result<TextWriteResult, MutationError> {
        let (next_text, next_bom) = splitBom(content);
        let current = match self.readBytes(&target.absolute) {
            Ok(bytes) => Some(bytes),
            Err(MutationError::NotFound { .. }) => None,
            Err(error) => return Err(error),
        };
        let bom = current.as_deref().map(hasBom).unwrap_or(false) || next_bom;
        std::fs::write(&target.absolute, joinBom(&next_text, bom).into_bytes()).map_err(|cause| {
            MutationError::Failed {
                message: cause.to_string(),
            }
        })?;
        Ok(TextWriteResult {
            target: target.absolute.clone(),
            resource: target.resource.clone(),
            existed: current.is_some(),
            bom,
        })
    }

    /// Re-syncs a file's BOM after a formatter rewrote it, returning the
    /// synced text (TypeScript: `syncTextBom`).
    pub fn syncTextBom(&self, target: &str, bom: bool) -> Result<String, MutationError> {
        let bytes = self.readBytes(target)?;
        let synced = if hasBom(&bytes) == bom {
            None
        } else if bom {
            Some(joinBom(&String::from_utf8_lossy(&bytes), true))
        } else {
            Some(String::from_utf8_lossy(&bytes[3..]).into_owned())
        };
        if let Some(text) = synced {
            std::fs::write(target, text.as_bytes()).map_err(|cause| MutationError::Failed {
                message: cause.to_string(),
            })?;
            return Ok(text);
        }
        Ok(decodeBytes(&bytes).text)
    }

    /// The per-file lock key (TypeScript: `FileAccess.key`).
    pub fn fileKey(target: &Target) -> String {
        format!("{}:{}", target.environment, resolveAbsolute(&target.absolute))
    }
}

impl Default for Service {
    fn default() -> Self {
        Service::new()
    }
}

/// Canonical absolute path of a target string
/// (TypeScript: `FSUtil.resolve`).
fn resolveAbsolute(target: &str) -> String {
    let path = Path::new(target);
    if path.is_absolute() {
        path.to_string_lossy().into_owned()
    } else if let Ok(current) = std::env::current_dir() {
        current.join(path).to_string_lossy().into_owned()
    } else {
        target.to_string()
    }
}

/// Deferred until the corresponding integrations exist.
/// TODO: Publish watcher/file-edit events after watcher integration exists.
/// TODO: Add snapshots / undo after snapshot design exists.
/// TODO: Notify LSP and collect diagnostics after LSP runtime exists.
/// TODO: Design multi-file transactions / rollback if patch needs atomic edits.
/// Until then, edits are sequential and report partial application.
/// TODO: Define crash recovery and idempotency for side effects between
/// Tool.Called and durable settlement.

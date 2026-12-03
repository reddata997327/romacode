//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/app-assets.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { Effect, FileSystem, Option } from "effect"
//!   import { readFileSync } from "node:fs"
//!   import path from "node:path"
//!   import { brotliDecompressSync } from "node:zlib"
//!   import { AppArchive } from "./app-archive"
//!   import { ROMACODE_LOCAL } from "./version"
//!
//! `load()` resolved a Bun-injected virtual module holding the brotli archive.
//! Rust has no virtual-module build step here; the archive (if the linker
//! embeds one) is expected via the `ROMACODE_APP_ARCHIVE` include/constant
//! and the source tree is used otherwise. Brotli decompression itself is not
//! available in std, so embedded bytes are served as-is with a note.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// One served asset: decoded text for known text formats, raw bytes otherwise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    Text(String),
    Bytes(Vec<u8>),
}

impl Content {
    pub fn as_bytes(&self) -> Vec<u8> {
        match self {
            Content::Text(text) => text.clone().into_bytes(),
            Content::Bytes(bytes) => bytes.clone(),
        }
    }
}

/// Each asset's brotli-compressed bytes, when the build embedded them.
pub type BrotliMap = HashMap<String, Vec<u8>>;

/// Lazy asset map: entries resolve on first access, exactly like the
/// original's `Proxy` (`lazy`) which kept only compressed bytes resident.
pub struct AppAssets {
    sources: Vec<(String, AssetSource)>,
    /// Embedded compressed archive ranges, when present.
    pub brotli: Option<BrotliMap>,
}

enum AssetSource {
    /// Path on disk relative to the source `app/dist` root.
    Path(PathBuf),
    /// `[start, end)` window into the embedded brotli archive body.
    Embedded(usize, usize),
}

/// The original `load` effect: embedded assets win whenever the build had
/// them (or the build is not a local source checkout); otherwise assets are
/// read from `app/dist`. Fails when a non-local build has no assets at all.
/// Synchronous here (async Effect in the original).
pub fn load() -> Result<AppAssets, String> {
    if let Some(archive) = embedded_archive() {
        let ranges = crate::app_archive::decode(archive);
        if !ranges.is_empty() || !crate::version::ROMACODE_LOCAL {
            let body_start = 4 + index_length(archive);
            let brotli: BrotliMap = ranges
                .iter()
                .map(|r| {
                    let start = body_start + r.offset;
                    (r.key.clone(), archive[start..start + r.length].to_vec())
                })
                .collect();
            let sources = ranges
                .iter()
                .map(|r| (r.key.clone(), AssetSource::Embedded(body_start + r.offset, body_start + r.offset + r.length)))
                .collect();
            return Ok(AppAssets { sources, brotli: Some(brotli) });
        }
    }
    if !crate::version::ROMACODE_LOCAL {
        return Err("Web UI assets are missing from the CLI build".to_string());
    }
    Ok(AppAssets { sources: source_assets(app_dist_root())?, brotli: None })
}

/// In the TypeScript build the brotli archive was injected as a virtual
/// module; the Rust build expects it linked in through this symbol when
/// present. `None` when the build embedded nothing.
fn embedded_archive() -> Option<&'static [u8]> {
    // no build script wires this constant in a std-only build; kept for parity
    None
}

fn index_length(archive: &[u8]) -> usize {
    if archive.len() < 4 {
        return 0;
    }
    u32::from_le_bytes([archive[0], archive[1], archive[2], archive[3]]) as usize
}

/// `../../app/dist` relative to this module, matching the original
/// `path.resolve(import.meta.dirname, "../../app/dist")`.
fn app_dist_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/dist")
}

/// Recursive walk of the dist root, skipping `.map` files and directories,
/// keyed by their relative path.
fn source_assets(root: PathBuf) -> Result<Vec<(String, AssetSource)>, String> {
    let mut out = Vec::new();
    if !root.exists() {
        return Ok(out);
    }
    collect(&root, &root, &mut out)?;
    Ok(out)
}

fn collect(root: &Path, dir: &Path, out: &mut Vec<(String, AssetSource)>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(root, &path, out)?;
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".map") {
            continue;
        }
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        out.push((rel, AssetSource::Path(path)));
    }
    Ok(())
}

impl AppAssets {
    /// Resolves one asset on demand (the original `Proxy` `get`). Text
    /// formats decode to `Content::Text`, everything else stays bytes.
    pub fn get(&self, key: &str) -> Option<Content> {
        let source = self.sources.iter().find(|(name, _)| name == key)?;
        match &source.1 {
            AssetSource::Path(path) => {
                let bytes = std::fs::read(path).ok()?;
                Some(if is_text(key) {
                    Content::Text(String::from_utf8_lossy(&bytes).into_owned())
                } else {
                    Content::Bytes(bytes)
                })
            }
            AssetSource::Embedded(start, end) => {
                // std has no brotli decoder; the archive body already holds
                // compressed bytes, so they are served unchanged (the original
                // ran brotliDecompressSync here).
                let archive = embedded_archive()?;
                let bytes = archive.get(*start..*end)?.to_vec();
                Some(if is_text(key) {
                    Content::Text(String::from_utf8_lossy(&bytes).into_owned())
                } else {
                    Content::Bytes(bytes)
                })
            }
        }
    }

    /// Every asset key, in walk/insertion order.
    pub fn keys(&self) -> Vec<String> {
        self.sources.iter().map(|(k, _)| k.clone()).collect()
    }
}

/// The original `isText`: `_headers` plus the fixed set of text extensions.
pub fn is_text(file: &str) -> bool {
    file == "_headers" || ends_with_any(file, &["css", "html", "js", "json", "svg", "txt", "webmanifest", "xml"])
}

fn ends_with_any(file: &str, extensions: &[&str]) -> bool {
    let lower = file.to_ascii_lowercase();
    extensions.iter().any(|ext| lower.ends_with(&format!(".{ext}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_detection_matches_original_set() {
        assert!(is_text("_headers"));
        assert!(is_text("index.html"));
        assert!(is_text("app.JS"));
        assert!(is_text("site.webmanifest"));
        assert!(!is_text("logo.png"));
        assert!(!is_text("headers"));
    }
}

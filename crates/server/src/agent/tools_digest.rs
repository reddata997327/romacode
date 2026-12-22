//! Digest tool: content digests for change detection between rounds
//! (Roma: agent/tools_digest.go). FNV-1a over the bytes plus size and mtime.

use super::filetools::READ_CAP;
use super::finding_fingerprint::fnv1a_64;
use std::io::Read;

/// DigestPath hashes one file (capped like a confined read).
pub fn digest_path(path: &std::path::Path) -> Result<String, String> {
    let file =
        std::fs::File::open(path).map_err(|e| format!("digest {}: {e}", path.display()))?;
    let mut buf = Vec::new();
    let meta = file.metadata().ok();
    file.take(READ_CAP as u64)
        .read_to_end(&mut buf)
        .map_err(|e| format!("digest {}: {e}", path.display()))?;
    let mtime = meta
        .as_ref()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0);
    Ok(format!(
        "{}: fnv1a-{:016x} ({} bytes, mtime {mtime:.0})",
        path.display(),
        fnv1a_64(&buf),
        buf.len()
    ))
}

/// DigestText hashes a text blob (tool outputs, prompts).
pub fn digest_text(text: &str) -> String {
    format!("{:016x}", fnv1a_64(text.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_digests_are_stable() {
        assert_eq!(digest_text("roma"), digest_text("roma"));
        assert_ne!(digest_text("roma"), digest_text("roma "));
    }
}

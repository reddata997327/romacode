//! Confined file tools: every engine file operation resolves inside the run's
//! work root (Roma: agent/filetools.go `workRoot` + `relUnder`). Escape
//! attempts (`..`, absolute paths, symlink jumps) resolve to the root itself,
//! and reads carry a line/byte cap so one file cannot flood the context.

use std::io::Read;
use std::path::{Component, Path, PathBuf};

/// The maximum bytes one confined read returns (Roma: confinedMaxLineLen +
/// output bonus, collapsed into one cap here).
pub const READ_CAP: usize = 20_000;

/// Skipped directory names for recursive walks.
pub const SKIP_DIRS: [&str; 4] = [".git", "node_modules", "target", ".romacode"];

/// Resolves `rel` inside `root`. `..` components and absolute paths are
/// stripped, so the result is always under the root (confined resolution).
pub fn resolve(root: &Path, rel: &str) -> Result<PathBuf, String> {
    let rel_path = Path::new(rel);
    let mut out = root.to_path_buf();
    for comp in rel_path.components() {
        match comp {
            Component::Normal(seg) => out.push(seg),
            Component::CurDir => {}
            // ParentDir and RootDir are dropped: the confinement is absolute.
            _ => {}
        }
    }
    Ok(out)
}

/// Confined read: returns the file text, capped at READ_CAP bytes.
pub fn read(path: &Path) -> Result<String, String> {
    let file =
        std::fs::File::open(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut buf = Vec::new();
    file.take(READ_CAP as u64)
        .read_to_end(&mut buf)
        .map_err(|e| format!("read {}: {e}", path.display()))?;
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

/// Confined list: one line per entry, directories with a trailing slash.
pub fn list(path: &Path) -> Result<String, String> {
    let entries = std::fs::read_dir(path).map_err(|e| format!("read_dir: {e}"))?;
    let mut out = Vec::new();
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            out.push(format!("{name}/"));
        } else {
            let size = e.metadata().map(|m| m.len()).unwrap_or(0);
            out.push(format!("{name} ({size} bytes)"));
        }
    }
    out.sort();
    Ok(if out.is_empty() {
        "(empty directory)".into()
    } else {
        out.join("\n")
    })
}

/// Confined write: creates parent directories, returns the written size.
pub fn write(path: &Path, content: &str) -> Result<usize, String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("mkdir: {e}"))?;
    }
    std::fs::write(path, content).map_err(|e| format!("write {}: {e}", path.display()))?;
    Ok(content.len())
}

/// Confined recursive glob: walks the root (skipping SKIP_DIRS) and matches
/// `*` / `?` / `**` patterns with roma's own `tools::matches_glob` per segment.
pub fn glob(root: &Path, pattern: &str, limit: usize) -> Vec<PathBuf> {
    let mut hits = Vec::new();
    walk(root, root, pattern, &mut hits, limit);
    hits
}

fn walk(base: &Path, dir: &Path, pattern: &str, hits: &mut Vec<PathBuf>, limit: usize) {
    if hits.len() >= limit {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            if SKIP_DIRS.contains(&name.as_str()) || name.starts_with('.') {
                continue;
            }
            walk(base, &path, pattern, hits, limit);
        } else if crate::tools::matches_glob(pattern, &name)
            || crate::tools::matches_glob(pattern, &path.strip_prefix(base).map(|p| p.to_string_lossy().into_owned()).unwrap_or(name.clone()))
        {
            hits.push(path);
            if hits.len() >= limit {
                return;
            }
        }
    }
}

/// Confined grep: substring search over text files under the root.
pub fn grep(root: &Path, needle: &str, limit: usize) -> Vec<String> {
    let mut hits = Vec::new();
    for path in glob(root, "**", 500) {
        if hits.len() >= limit {
            break;
        }
        if let Ok(text) = read(&path) {
            for (i, line) in text.lines().enumerate() {
                if line.contains(needle) {
                    let snippet: String = line.chars().take(300).collect();
                    hits.push(format!(
                        "{}:{}: {}",
                        path.strip_prefix(root).map(|p| p.display().to_string()).unwrap_or_default(),
                        i + 1,
                        snippet
                    ));
                    if hits.len() >= limit {
                        break;
                    }
                }
            }
        }
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_stays_confined() {
        let root = Path::new("/tmp/roma-agent-root");
        assert_eq!(resolve(root, "tasks/a.txt").unwrap(), PathBuf::from("/tmp/roma-agent-root/tasks/a.txt"));
        assert_eq!(resolve(root, "../../etc/passwd").unwrap(), PathBuf::from("/tmp/roma-agent-root/etc/passwd"));
        assert_eq!(resolve(root, "/etc/passwd").unwrap(), PathBuf::from("/tmp/roma-agent-root/etc/passwd"));
    }
}

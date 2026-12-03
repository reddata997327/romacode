//! Rust counterpart of the TypeScript module `romacode/packages/util/src/path.ts`.
//!
//! Original imports: none (module-local only).

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

const MAX_LINE_NUMBER: i64 = 1_000_000;

/// `getFilename(path)` - the final path segment, with trailing slashes ignored.
pub fn getFilename(path: Option<&str>) -> String {
    let path = match path {
        None | Some("") => return String::new(),
        Some(p) => p,
    };
    let trimmed = path.trim_end_matches(['/', '\\']);
    match trimmed.rfind(['/', '\\']) {
        Some(index) => trimmed[index + 1..].to_string(),
        None => trimmed.to_string(),
    }
}

/// `getDirectory(path)` - everything before the final segment, slash-terminated.
pub fn getDirectory(path: Option<&str>) -> String {
    let path = match path {
        None | Some("") => return String::new(),
        Some(p) => p,
    };
    let trimmed = path.trim_end_matches(['/', '\\']);
    let parts: Vec<&str> = trimmed.split(['/', '\\']).collect();
    if parts.len() <= 1 {
        return String::new();
    }
    format!("{}/", parts[..parts.len() - 1].join("/"))
}

/// `getFilenameTruncated(path, maxLength = 20)` - filename clipped to
/// `maxLength` with an ellipsis before the extension.
pub fn getFilenameTruncated(path: Option<&str>, maxLength: usize) -> String {
    let filename = getFilename(path);
    if filename.chars().count() <= maxLength {
        return filename;
    }
    let last_dot = filename.rfind('.');
    let extension = match last_dot {
        Some(0) | None => String::new(),
        Some(idx) => filename[idx..].to_string(),
    };
    let available = maxLength as isize - extension.chars().count() as isize - 1;
    if available <= 0 {
        return filename.chars().take(maxLength.saturating_sub(1)).collect::<String>() + "\u{2026}";
    }
    let head: String = filename.chars().take(available as usize).collect();
    format!("{}\u{2026}{}", head, extension)
}

/// `truncateMiddle(text, maxLength = 20)` - keep both ends of the text.
pub fn truncateMiddle(text: &str, maxLength: usize) -> String {
    if maxLength == 0 {
        return String::new();
    }
    let len = text.chars().count();
    if len <= maxLength {
        return text.to_string();
    }
    let available = maxLength - 1;
    let start = (available + 1) / 2;
    let end = available / 2;
    if end == 0 {
        return text.chars().take(start).collect::<String>() + "\u{2026}";
    }
    let head: String = text.chars().take(start).collect();
    let tail: String = text.chars().skip(len - end).collect();
    format!("{}\u{2026}{}", head, tail)
}

fn is_drive(value: &str) -> bool {
    if value.chars().count() != 2 {
        return false;
    }
    let mut chars = value.chars();
    let first = chars.next().unwrap();
    let second = chars.next().unwrap();
    second == ':' && first.is_ascii_alphabetic()
}

fn trim_trailing_slashes(value: &str) -> &str {
    value.trim_end_matches('/')
}

fn is_windows_path(value: &str) -> bool {
    value.chars().nth(1) == Some(':') || value.starts_with("\\\\")
}

/// A comparable form of a directory path: forward slashes for Windows paths,
/// no trailing slash except on roots.
pub fn comparable_path(path: &str) -> String {
    let value = if is_windows_path(path) {
        path.replace('\\', "/")
    } else {
        path.to_string()
    };
    let trimmed = trim_trailing_slashes(&value).to_string();
    if trimmed.is_empty() && value.starts_with('/') {
        return "/".to_string();
    }
    if is_drive(&trimmed) {
        return format!("{}/", trimmed);
    }
    trimmed
}

/// Like `comparable_path`, plus case-insensitive normalization for Windows
/// drive and UNC paths.
pub fn comparable_path_key(path: &str) -> String {
    let key = comparable_path(path);
    let driveish = {
        let mut chars = key.chars();
        match (chars.next(), chars.next(), chars.next()) {
            (Some(a), Some(':'), Some('/')) => a.is_ascii_alphabetic(),
            _ => false,
        }
    };
    if driveish || key.starts_with("//") {
        key.to_lowercase()
    } else {
        key
    }
}

/// `child` is `parent` or inside it. Windows drive and UNC paths compare
/// case-insensitively.
pub fn contains_directory(parent: &str, child: &str) -> bool {
    let root = comparable_path_key(parent);
    let target = comparable_path_key(child);
    let prefix = if root.ends_with('/') {
        root.clone()
    } else {
        format!("{}/", root)
    };
    target == root || target.starts_with(&prefix)
}

pub fn same_directory(a: &str, b: &str) -> bool {
    contains_directory(a, b) && contains_directory(b, a)
}

/// `encodeURIComponent` equivalent used by `encodeFilePath`.
fn uri_encode_component(segment: &str) -> String {
    let mut out = String::with_capacity(segment.len());
    for byte in segment.as_bytes() {
        let c = *byte as char;
        let unreserved = c.is_ascii_alphanumeric()
            || matches!(c, '-' | '_' | '.' | '!' | '~' | '*' | '\'' | '(' | ')');
        if unreserved {
            out.push(c);
        } else {
            out.push_str(&format!("%{:02X}", byte));
        }
    }
    out
}

pub fn encodeFilePath(filepath: &str) -> String {
    // Normalize Windows paths: convert backslashes to forward slashes.
    let normalized = filepath.replace('\\', "/");
    // Handle Windows absolute paths (D:/path -> /D:/path for proper file:// URLs).
    let rooted = if normalized
        .chars()
        .next()
        .map(|c| c.is_ascii_alphabetic())
        .unwrap_or(false)
        && normalized.chars().nth(1) == Some(':')
    {
        format!("/{}", normalized)
    } else {
        normalized
    };
    // Encode each path segment (preserving forward slashes as path separators).
    // Keep the colon in Windows drive letters (`/C:/...`) so downstream file
    // URL parsers can reliably detect drives.
    rooted
        .split('/')
        .enumerate()
        .map(|(index, segment)| {
            if index == 1 && segment.len() == 2 && segment.ends_with(':') && segment.chars().next().map(|c| c.is_ascii_alphabetic()).unwrap_or(false) {
                segment.to_string()
            } else {
                uri_encode_component(segment)
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

// ---------------------------------------------------------------------------
// Line-range suffix parsing (#L12, #L12-L34, file.rs:12, file.rs:12:3-4)
// ---------------------------------------------------------------------------

/// A validated line range; `None` when out of `[1, MAX_LINE_NUMBER]`.
pub type LineRange = Option<(usize, usize)>;

fn to_line_range(first: i64, second: i64) -> LineRange {
    if first < 1 || second < 1 || first > MAX_LINE_NUMBER || second > MAX_LINE_NUMBER {
        return None;
    }
    Some((first.min(second) as usize, first.max(second) as usize))
}

fn parse_digits(value: &str) -> Option<i64> {
    if value.is_empty() || !value.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    value.parse::<i64>().ok()
}

/// `isLineRangeHash(hash)` - matches `#L(\d+)(C\d+)?(-L?(\d+)(C\d+)?)?`.
pub fn isLineRangeHash(hash: &str) -> bool {
    let body = hash.strip_prefix("#L").unwrap_or_else(|| hash.strip_prefix("#l").unwrap_or(""));
    if body.is_empty() {
        return false;
    }
    let mut parts = body.splitn(2, '-');
    let first = parts.next().unwrap_or("");
    let second = parts.next().unwrap_or("");
    let parse_node = |node: &str| -> bool {
        let node = node.strip_prefix('L').unwrap_or_else(|| node.strip_prefix('l').unwrap_or(node));
        let mut segments = node.splitn(2, 'C');
        let line = segments.next().unwrap_or("");
        let column = segments.next().unwrap_or("");
        parse_digits(line).is_some() && (column.is_empty() || parse_digits(column).is_some())
    };
    parse_node(first) && (second.is_empty() || parse_node(second))
}

fn parse_hash_suffix(input: &str) -> Option<(String, LineRange)> {
    let index = input.find("#L").or_else(|| input.find("#l"))?;
    let (path, hash) = input.split_at(index);
    let body = &hash[2..];
    let mut parts = body.splitn(2, '-');
    let first_raw = parts.next().unwrap_or("");
    let second_raw = parts.next().unwrap_or("");
    let first_node = first_raw.strip_prefix('L').or_else(|| first_raw.strip_prefix('l')).unwrap_or(first_raw);
    let mut segments = first_node.splitn(2, 'C');
    let first = parse_digits(segments.next().unwrap_or(""))?;
    let second = match second_raw {
        "" => first,
        node => {
            let node = node.strip_prefix('L').or_else(|| node.strip_prefix('l')).unwrap_or(node);
            let node = node.split('C').next().unwrap_or(node);
            parse_digits(node).unwrap_or(first)
        }
    };
    Some((path.to_string(), to_line_range(first, second)))
}

fn parse_colon_suffix(input: &str) -> Option<(String, LineRange)> {
    // `^(.*?):(\d+)(?::\d+)?(?:-(\d+)(?::\d+)?)?:?$`
    let colon = input.rfind(':')?;
    let (path_part, rest) = input.split_at(colon);
    let rest = rest.trim_start_matches(':');
    let mut parts = rest.splitn(2, '-');
    let first_part = parts.next().unwrap_or("");
    let second_part = parts.next().unwrap_or("");
    let mut first_segments = first_part.splitn(2, ':');
    let first = parse_digits(first_segments.next().unwrap_or(""))?;
    let second = match second_part {
        "" => first,
        node => parse_digits(node.split(':').next().unwrap_or(node)).unwrap_or(first),
    };
    // A bare `C:` drive prefix is not a line suffix.
    if path_part.len() <= 2
        && path_part
            .chars()
            .last()
            .map(|c| c == ':' || c.is_ascii_alphabetic())
            .unwrap_or(false)
    {
        return None;
    }
    if path_part.is_empty() {
        return None;
    }
    Some((path_part.to_string(), to_line_range(first, second)))
}

/// `parsePathLineSuffix(input)` - split a path from a trailing line/selection
/// marker such as `#L10`, `#L10-L20`, `file:10` or `file:10-20`.
pub fn parsePathLineSuffix(input: &str) -> (String, LineRange) {
    if let Some((path, selection)) = parse_hash_suffix(input) {
        return (path, selection);
    }
    if let Some((path, selection)) = parse_colon_suffix(input) {
        return (path, selection);
    }
    (input.to_string(), None)
}

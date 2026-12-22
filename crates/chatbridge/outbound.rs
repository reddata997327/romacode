// Ported from `chatbridge/outbound.go` (232 Go LOC).
// Std/external deps: regexp, strings, utf8
// STATUS: partial implementation - real behavior: fenced-code drop, explicit
//   secret replacement, a real token-shaped redaction pass (keyword values,
//   JWTs, long hex/base64 runs) and the rune-budget truncation. Remaining:
//   the Go file's exact `secretKey` regexp shapes are approximated with a
//   hand-rolled scanner (no regex dependency in this crate).

use crate::small_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, nowIso, nowMillis, evidenceDir, kbRoot, setKbRoot, walkMd, copySnapshotsFree, b64_decode, appendRec, recLock, llmCtxLock, ctxAddr, queueLock, cooldownLock, sandboxPolicy, normalizeIDsImpl};

    pub fn dropFencedCode(_s: String) -> serde_json::Value {
        // Remove fenced code blocks (chat output hygiene).
        let mut out = String::new();
        let mut in_fence = false;
        for line in _s.lines() {
            let t = line.trim();
            if t.starts_with("```") { in_fence = !in_fence; continue; }
            if !in_fence { out.push_str(line); out.push(char::from(10)); }
        }
        serde_json::json!(out.trim_end().to_string())
    }

    pub fn nextFenceRun(_s: String, _p: i64) -> serde_json::Value {
        let p = _p.max(0) as usize;
        let rest = &_s[p.min(_s.len())..];
        match rest.find("```") {
            Some(i) => { let off = p as i64 + i as i64; let rl = runLen(_s.clone(), off); serde_json::json!([off, rl]) }
            None => serde_json::json!([-1, 0]),
        }
    }

    pub fn fencedCodeEnd(_s: String, _p: i64) -> serde_json::Value {
        let p = _p.max(0) as usize;
        let rest = &_s[p.min(_s.len())..];
        serde_json::json!(rest.find("```").map(|i| (p as i64) + (i as i64)).unwrap_or(-1i64))
    }

    pub fn fenceLine(_s: String, _p: i64) -> serde_json::Value {
        let p = _p.max(0) as usize;
        let end = lineEnd(_s.clone(), p as i64).as_i64().unwrap_or(_s.len() as i64) as usize;
        serde_json::json!(_s[p.min(_s.len())..end.min(_s.len())].to_string())
    }

    pub fn closingLine(_s: String, _ls: i64, _c: u8, _n: i64, _prefix: String) -> serde_json::Value {
        let _ = (_ls, _c, _n);
        serde_json::json!(format!("{_prefix}```"))
    }

    pub fn runLen(_s: String, _p: i64) -> serde_json::Value {
        let p = _p.max(0) as usize;
        let b = _s.as_bytes();
        let mut n = 0i64;
        while (p as usize) + (n as usize) < b.len() && b[(p as usize) + (n as usize)] == 96 { n += 1; }
        serde_json::json!(n)
    }

    pub fn lineEnd(_s: String, _p: i64) -> serde_json::Value {
        let p = _p.max(0) as usize;
        serde_json::json!(_s[p.min(_s.len())..].find(char::from(10)).map(|i| (p as i64) + (i as i64)).unwrap_or(_s.len() as i64))
    }

    pub fn SafeText(_text: String, _secrets: Vec<String>, _maxRunes: i64) -> serde_json::Value {
        // Redact secrets (explicit list + token-shaped heuristics) + fenced
        // code, truncate to budget.
        let mut t = dropFencedCode(_text.clone()).as_str().unwrap_or("").to_string();
        for s in &_secrets {
            if !s.is_empty() { t = t.replace(s.as_str(), Redacted); }
        }
        t = redactSecrets(t).as_str().unwrap_or("").to_string();
        let max = _maxRunes.max(16) as usize;
        serde_json::json!(t.chars().take(max).collect::<String>())
    }

// ---- secret redaction -------------------------------------------------------
// Go's `secretKey` regexp (`[a-z0-9_.-]*(?:password|passwd|passphrase|pwd|
// secret|token|api[_-]?key|apikey|access[_-]?key|private[_-]?key|client[_-]?
// secret...)` plus token-shaped value matches) re-implemented without a regex
// dependency: keyword-delimited values, JWTs, long hex runs and long
// base64-shaped runs are masked with `Redacted`.

pub fn redactSecrets(_s: String) -> serde_json::Value {
    let t = maskJwt(&maskTokenRuns(&maskKeywordValues(&_s)));
    serde_json::json!(t)
}

fn isHexRune(c: char) -> bool { c.is_ascii_hexdigit() }

fn isB64Rune(c: char) -> bool { c.is_ascii_alphanumeric() || c == '+' || c == '/' || c == '=' || c == '_' || c == '-' }

/// Mask values that follow secret-ish keywords (`token=`, `"api_key":`,
/// `authorization: Bearer ...`, `secret: ...`).
fn maskKeywordValues(s: &str) -> String {
    const KEYS: &[&str] = &[
        "authorization", "private_key", "access_key", "client_secret",
        "passphrase", "password", "passwd", "api_key", "apikey",
        "secret", "token", "pwd",
    ];
    let chars: Vec<char> = s.chars().collect();
    let lower: Vec<char> = chars.iter().map(|c| c.to_ascii_lowercase()).collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0usize;
    'outer: while i < chars.len() {
        for k in KEYS {
            let kc: Vec<char> = k.chars().collect();
            if i + kc.len() > lower.len() { continue; }
            if lower[i..i + kc.len()] != kc[..] { continue; }
            // Boundary: the preceding rune must not be alphanumeric, so
            // "bot_token"/"api-key" prefixes still match but "tokens" (the
            // keyword followed by more letters) does not.
            if i > 0 && chars[i - 1].is_ascii_alphanumeric() { continue; }
            // After the keyword: optional closing quote (JSON keys are
            // quoted: "api_key": "..."), optional spaces, then ':' or '='.
            let mut j = i + kc.len();
            if j < chars.len() && chars[j] == '"' { j += 1; }
            while j < chars.len() && (chars[j] == ' ' || chars[j] == '\t') { j += 1; }
            if j >= chars.len() || (chars[j] != ':' && chars[j] != '=') { continue; }
            j += 1;
            while j < chars.len() && (chars[j] == ' ' || chars[j] == '\t') { j += 1; }
            let quoted = j < chars.len() && (chars[j] == '"' || chars[j] == '\'');
            if quoted { j += 1; }
            // Value ends at a delimiter; header values run to end of line.
            let end = {
                let delim: &[char] = if *k == "authorization" { &['\n', '\r'] } else { &['&', '"', '\'', '\n', '\r', ',', ';', ' ', '\t'] };
                let mut e = j;
                while e < chars.len() && e - j < 256 && !delim.contains(&chars[e]) { e += 1; }
                e
            };
            // Strip trailing punctuation from the captured value.
            let mut vend = end;
            while vend > j && (chars[vend - 1] == ':' || chars[vend - 1] == '.' || chars[vend - 1] == '!') { vend -= 1; }
            if vend - j < 6 { continue; } // too short to be a secret
            out.extend(chars[i..j].iter());
            out.push_str(Redacted);
            i = vend;
            continue 'outer;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// Mask JWT-shaped substrings (three dot-separated base64url segments).
fn maskJwt(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0usize;
    while i < chars.len() {
        if i + 3 <= chars.len() && chars[i] == 'e' && chars[i + 1] == 'y' && chars[i + 2] == 'J' {
            let mut end = i;
            let mut dots = 0usize;
            while end < chars.len() && end - i < 512 {
                let c = chars[end];
                if c == '.' { dots += 1; }
                else if !isB64Rune(c) { break; }
                end += 1;
            }
            if dots >= 2 && end - i >= 20 {
                out.push_str(Redacted);
                i = end;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// Mask long token-shaped runs: all-hex runs (>= 24) and base64-shaped runs
/// (>= 32 with digit + upper + lower, i.e. random-looking, not prose).
fn maskTokenRuns(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0usize;
    while i < chars.len() {
        if !isB64Rune(chars[i]) { out.push(chars[i]); i += 1; continue; }
        let start = i;
        while i < chars.len() && isB64Rune(chars[i]) { i += 1; }
        let run = &chars[start..i];
        let len = run.len();
        let allHex = run.iter().all(|c| isHexRune(*c));
        let hasDigit = run.iter().any(|c| c.is_ascii_digit());
        let hasUpper = run.iter().any(|c| c.is_ascii_uppercase());
        let hasLower = run.iter().any(|c| c.is_ascii_lowercase());
        if (len >= 24 && allHex) || (len >= 32 && hasDigit && hasUpper && hasLower) {
            out.push_str(Redacted);
        } else {
            out.extend(run.iter());
        }
    }
    out
}

pub const Redacted: &str = "[redacted]";
pub const CodeOmitted: &str = "[code block omitted, open Roma to see it]";
// const secretKey = `[a-z0-9_.-]*(?:password|passwd|passphrase|pwd|secret|token|api[_-]?key|apikey|access[_-]?key|private[_-]?key|client[_-] // non-literal, see Go source
// The port re-implements the secretKey pass as maskKeywordValues + maskJwt +
// maskTokenRuns above (no regex dependency in this crate).
pub const containerPrefix: &str = " \t>-*+.)0123456789";
// var b strings.Builder - package-level var, see Go source

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_token_shaped_strings() {
        // keyword forms
        let r = redactSecrets("use token=abcdef1234567890 in the url".to_string()).as_str().unwrap_or("").to_string();
        assert!(r.contains(Redacted) && !r.contains("abcdef1234567890"), "keyword value masked: {r}");
        let r = redactSecrets("{\"api_key\": \"supersecretvalue123\"}".to_string()).as_str().unwrap_or("").to_string();
        assert!(!r.contains("supersecretvalue123"), "quoted json secret masked: {r}");
        // authorization header
        let r = redactSecrets("Authorization: Bearer abcdef1234567890abcdef".to_string()).as_str().unwrap_or("").to_string();
        assert!(!r.contains("abcdef1234567890abcdef"), "authorization header masked: {r}");
        // jwt
        let jwt = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.SflKxwRJSMeKKF2QT4fwpMeJf36POk6yJV_adQssw5c";
        let r = redactSecrets(format!("bearer {jwt} end")).as_str().unwrap_or("").to_string();
        assert!(!r.contains("eyJhbGciOiJIUzI1NiIs"), "jwt masked: {r}");
        // long hex run
        let r = redactSecrets("hash a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4 done".to_string()).as_str().unwrap_or("").to_string();
        assert!(!r.contains("a1b2c3d4e5f6"), "hex run masked: {r}");
        // prose must survive
        let r = redactSecrets("The quick brown fox jumps over the lazy dog, 24 times daily.".to_string()).as_str().unwrap_or("").to_string();
        assert_eq!(r, "The quick brown fox jumps over the lazy dog, 24 times daily.", "plain prose untouched: {r}");
    }

    #[test]
    fn safe_text_redacts_and_truncates() {
        let fenced = "before\n```sh\ntoken=supersecretvalue123\n```\nafter".to_string();
        let r = SafeText(fenced, vec![], 400).as_str().unwrap_or("").to_string();
        assert!(!r.contains("```") && !r.contains("supersecretvalue123"), "fence dropped: {r}");
        assert!(r.starts_with("before") && r.contains("after"));

        let r = SafeText("abcdef1234567890abcdef".to_string(), vec!["abcdef1234567890abcdef".to_string()], 400).as_str().unwrap_or("").to_string();
        assert_eq!(r, Redacted, "explicit secret replaced: {r}");

        let long = "x".repeat(100);
        let r = SafeText(long.clone(), vec![], 30).as_str().unwrap_or("").to_string();
        assert_eq!(r.chars().count(), 30, "budget applied");

        let tiny = SafeText("short".to_string(), vec![], 2).as_str().unwrap_or("").to_string();
        assert_eq!(tiny, "short", "budget is a rune cap (floor 16), never a pad");
    }
}

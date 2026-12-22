// Ported from `guard/guard.go` (442 Go LOC).
// Internal deps: intercept
// Std/external deps: context, json, fmt, maps, net, regexp, strconv, strings
// STATUS: real implementation - the preToolUse gate compiles a static
// destructive-command pattern set with the `regex` crate (case-insensitive)
// and merges it with the configured denylist from gate_lock(); deny returns
// keep the original {"decision","reason"} keys plus a "matched" field naming
// the pattern that fired. The `targetGate` interface remains a documented
// placeholder (data struct, no methods).

use crate::guard_shared::{err_obj, ok_obj, jstr, ji64, jarr, gate_lock, events_lock, record_event};
#[derive(Debug, Clone, Default)]
pub struct AuditEntry {
    pub TS: i64,
    pub Tool: String,
    pub Action: serde_json::Value,
    pub Reason: String,
    pub Command: String,
}

#[derive(Debug, Clone, Default)]
pub struct Guard {
    pub mu: serde_json::Value,
    pub audit: Vec<serde_json::Value>,
    pub attrib: serde_json::Value,
    pub reg: Option<Box<serde_json::Value>>,
    pub interceptor: Option<Box<serde_json::Value>>,
    pub targetOnly: serde_json::Value,
    pub gate: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct ruleDecision {
    pub dec: serde_json::Value,
    pub tool: String,
    pub input: Vec<u8>,
    pub ok: bool,
}

/// Go interface `targetGate` ported as a data placeholder; method set:
///   CheckTargets(ctx context.Context, scope intercept.TargetScope, toolName string, input []byte) ([]intercept.TargetRequest, intercept.TargetResult)
///   RequestTargets(ctx context.Context, scope intercept.TargetScope, toolName string, input []byte, targets []intercept.TargetRequest, ask *intercept.Decision) intercept.TargetResult
///
/// PLUG POINT (preToolUse flow below): in the Go engine, a target-gated tool
/// ran `targetGate.CheckTargets(...)` right after the tool-denylist check and
/// before the destructive-command scan; a TargetResult of block denied the
/// call with `BlockMessage(res)` (see TargetBlockMessage below). This port
/// keeps the destructive scan inline; wiring CheckTargets back in means
/// inserting that call at the marked step 2 in `preToolUse`.
#[derive(Debug, Clone, Default)]
pub struct targetGate { pub _iface: () }

// ---- destructive-command pattern set (compiled once) ------------------------
// Every pattern is case-insensitive; the regex crate has no lookaround, so
// variants are spelled out. `matched` in the deny result carries the pattern
// source that fired.
const DESTRUCTIVE_PATTERNS: &[(&str, &str)] = &[
    // rm with combined recursive+force flags in either order: rm -rf, rm -fr,
    // rm -Rf, rm -rvf, rm --recursive... (short combos only).
    ("rm -r+f/-f+r combined flags", r#"(?i)\brm\s+(?:-{1,2}[a-z0-9][a-z0-9-]*\s+)*-(?:[a-z]*r[a-z]*f|[a-z]*f[a-z]*r)[a-z]*\b"#),
    // rm with recursive and force spelled as separate flags: rm -r -f x.
    ("rm -r ... -f separate flags", r#"(?i)\brm\s+(?:-{1,2}[a-z0-9][a-z0-9-]*\s+)*-{1,2}(?:r|recursive)\s+(?:-{1,2}[a-z0-9][a-z0-9-]*\s+)*-{1,2}(?:f|force)\b"#),
    // ... and in the reverse order: rm -f -r x.
    ("rm -f ... -r separate flags", r#"(?i)\brm\s+(?:-{1,2}[a-z0-9][a-z0-9-]*\s+)*-{1,2}(?:f|force)\s+(?:-{1,2}[a-z0-9][a-z0-9-]*\s+)*-{1,2}(?:r|recursive)\b"#),
    // rm --no-preserve-root (the root-protection bypass).
    ("rm --no-preserve-root", r#"(?i)\brm\b[^;\n]*--no-preserve-root"#),
    // recursive rm pointed at a root/home wildcard target: rm -rf /, rm -rf /*,
    // rm -r ~, rm -rf ~/*, rm -rf $HOME.
    ("rm recursive at root/home", r#"(?i)\brm\s+(?:-{1,2}[a-z0-9][a-z0-9-]*\s+)+["']?(/|/\*|~|~/\*|\$HOME\*?)(?:\s|$|["'])"#),
    // mkfs and its per-fs siblings (mkfs.ext4 ...).
    ("mkfs", r#"(?i)\bmkfs(?:\.[a-z0-9]+)?\b"#),
    // dd writing into a device node: dd ... of=/dev/sda.
    ("dd of=/dev/*", r#"(?i)\bdd\b[^;\n]*\bof=/dev/"#),
    // wipefs (signature/table wipe) anywhere.
    ("wipefs", r#"(?i)\bwipefs\b"#),
    // partition/disk tools pointed at a device or an erase verb.
    ("fdisk/parted/diskutil on a device", r#"(?i)\b(?:parted|fdisk|sfdisk|cfdisk|gdisk|sgdisk|diskutil)\b[^;\n]*\b(?:/dev/|eraseDisk|eraseVolume|zeroDisk|randomDisk|zap)"#),
    // the classic fork bomb :(){ :|:& };:
    ("fork bomb", r#"(?i):\(\)\s*\{\s*:\s*\|\s*:\s*&\s*\}\s*;\s*:"#),
    // power state changes.
    ("shutdown/reboot/halt/poweroff", r#"(?i)\b(?:shutdown|reboot|halt|poweroff)\b"#),
    ("init 0 / init 6", r#"(?i)\binit\s+[06]\b"#),
    // recursive chmod with any mode against /, /*, ~, ~/*, $HOME.
    ("chmod -R on root/home", r#"(?i)\bchmod\s+(?:-{1,2}[a-z0-9-]+\s+)*-[a-z]*r[a-z]*\s+(?:\d{3,4}|[ugoa]*[+\-=][rwxstX]+)\s+["']?(/|/\*|~|~/\*|\$HOME\*?)(?:\s|$|["'])"#),
    // credential exfiltration: private key paths and names.
    (".ssh/id_* path", r#"(?i)\.ssh[/\\]id_"#),
    ("id_rsa/id_ed25519 key name", r#"(?i)\bid_(?:rsa|dsa|ecdsa|ed25519)\b"#),
    (".aws/credentials path", r#"(?i)\.aws[/\\]credentials"#),
    // .netrc read into a fetch tool (either order).
    (".netrc into curl/wget", r#"(?i)(?:\.netrc\b[^;\n]*\b(?:curl|wget|ftp|ncftp)\b)|(?:\b(?:curl|wget)\b[^;\n]*\.netrc\b)"#),
    // force pushes to main/master: flag before ref, ref before flag, +refspec.
    ("git push --force ... main/master", r#"(?i)\bgit\s+push\b[^;\n]*-{1,2}f\S*\s[^;\n]*\b(?:main|master)\b"#),
    ("git push ... main/master --force", r#"(?i)\bgit\s+push\b[^;\n]*\b(?:main|master)\b[^;\n]*-{1,2}f\S*"#),
    ("git push +main/+master refspec", r#"(?i)\bgit\s+push\b[^;\n]*\+\S*(?:main|master)\b"#),
    // pipe-to-shell: curl/wget/fetch ... | sh/bash/zsh/dash/ksh/fish (sudo
    // and /bin/ prefixes tolerated).
    ("curl/wget piped to shell", r#"(?i)\b(?:curl|wget|fetch)\b[^|\n]{0,500}\|\s*(?:sudo\s+)?(?:/usr/bin/|/bin/)?(?:ba|z|da|k|fi)?sh\b"#),
];

/// Compile the static set once. A constant pattern that fails to compile is a
/// programmer error; `destructive_patterns_compile` in the tests pins that.
fn staticPatterns() -> &'static Vec<(&'static str, regex::Regex)> {
    static SET: std::sync::OnceLock<Vec<(&'static str, regex::Regex)>> = std::sync::OnceLock::new();
    SET.get_or_init(|| {
        DESTRUCTIVE_PATTERNS.iter()
            .filter_map(|(name, re)| regex::Regex::new(re).ok().map(|r| (*name, r)))
            .collect()
    })
}

/// The configured denylist also accepts regex patterns under `deny_patterns`
/// (compiled per call from gate_lock(), case-insensitive like the static set;
/// a bad pattern yields a truthful config error instead of a panic).
/// Returns Err(<pattern>, <compile error>) so the caller can fail safe.
fn compiledConfigPatterns(g: &serde_json::Value) -> Result<Vec<(String, regex::Regex)>, (String, String)> {
    let mut out = vec![];
    for p in jarr(g, "deny_patterns") {
        let pat = match p.as_str() { Some(s) => s.to_string(), None => continue };
        match regex::Regex::new(&format!("(?i){pat}")) {
            Ok(r) => out.push((pat.clone(), r)),
            Err(e) => return Err((pat, e.to_string())),
        }
    }
    Ok(out)
}

/// Scan the assembled tool input text against the static + configured sets.
/// First match wins; the returned string is the pattern that fired.
fn firstDestructiveMatch(text: &str, configured: &[(String, regex::Regex)]) -> Option<String> {
    for (name, re) in staticPatterns() {
        if re.is_match(text) { return Some(format!("{name} [{re}]")); }
    }
    for (pat, re) in configured {
        if re.is_match(text) { return Some(pat.clone()); }
    }
    None
}

impl Guard {
    pub fn setGate(_gate: serde_json::Value) -> serde_json::Value {
        *gate_lock() = _gate.clone();
        _gate
    }
    pub fn Hooks() -> serde_json::Value {
        serde_json::json!({"pre": "preToolUse", "post": "postToolUse"})
    }
    pub fn preToolUse(_tool: String, _input: serde_json::Value) -> serde_json::Value {
        // The guard gate, in the Go engine's order:
        //   1. tool denylist from gate_lock() (`deny_tools`);
        //   2. targetGate plug point - CheckTargets/RequestTargets would run
        //      here for target-gated tools (see the `targetGate` doc comment);
        //   3. destructive-command scan: the compiled static pattern set plus
        //      configured `deny_patterns` regexes from gate_lock().
        // Deny decisions keep the {"decision","reason"} shape and add
        // "matched" with the pattern that fired. A configured deny pattern
        // that does not compile returns a truthful config error (fail-safe
        // deny, `config_error: true`) instead of panicking or silently
        // skipping the pattern.
        let g = gate_lock().clone();
        let deny = jarr(&g, "deny_tools");
        if deny.iter().any(|d| d.as_str() == Some(_tool.as_str())) {
            return serde_json::json!({"decision": "deny", "reason": "tool denylisted", "matched": _tool});
        }
        let configured = match compiledConfigPatterns(&g) {
            Ok(c) => c,
            Err((pat, e)) => {
                return serde_json::json!({
                    "decision": "deny",
                    "reason": format!("guard config: invalid deny pattern {pat:?}: {e}"),
                    "matched": pat,
                    "config_error": true,
                });
            }
        };
        let text = match &_input {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        if let Some(matched) = firstDestructiveMatch(&text, &configured) {
            return serde_json::json!({"decision": "deny", "reason": "destructive command", "matched": matched});
        }
        serde_json::json!({"decision": "allow"})
    }
    pub fn gateScope() -> serde_json::Value {
        gate_lock().clone()
    }
    pub fn applyIntercept(_decision: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"applied": _decision})
    }
    pub fn requestTargets(_input: serde_json::Value) -> serde_json::Value {
        // Targets referenced by a tool input (host/url fields), extended with
        // a regex scan for http(s) URLs across the input's string values.
        let mut out = vec![];
        for k in ["host", "url", "target", "domain"] {
            if let Some(v) = _input.get(k).and_then(|x| x.as_str()).filter(|s| !s.is_empty()) {
                out.push(serde_json::json!({"field": k, "value": v.to_string()}));
            }
        }
        // Regex extension: harvest explicit URLs from string inputs (or from
        // any string field), deduped against the declared fields, bounded so
        // a hostile input cannot balloon the target list.
        let url_re = regex::Regex::new(r#"(?i)\bhttps?://[^\s"'<>\\]+"#).expect("static url pattern");
        let mut urls: Vec<String> = vec![];
        let mut collect = |s: &str| {
            for m in url_re.find_iter(s) {
                let u = m.as_str().trim_end_matches(['.', ',', ')', ']', '}']).to_string();
                if u.is_empty() || out.len() + urls.len() >= 16 { continue; }
                let declared = out.iter().any(|t| jstr(t, "value") == u);
                if !declared && !urls.contains(&u) { urls.push(u); }
            }
        };
        match &_input {
            serde_json::Value::String(s) => collect(s),
            serde_json::Value::Object(map) => {
                for (_k, v) in map {
                    if let Some(s) = v.as_str() { collect(s); }
                }
            }
            _ => {}
        }
        for u in urls {
            out.push(serde_json::json!({"field": "url", "value": u}));
        }
        serde_json::json!(out)
    }
    pub fn postToolUse(_tool: String, _result: serde_json::Value) -> serde_json::Value {
        record_event(format!("post:{_tool}"), _result.clone());
        serde_json::json!({"recorded": true, "tool": _tool})
    }
    pub fn Attributions() -> serde_json::Value {
        serde_json::json!(events_lock().len())
    }
    pub fn block(_reason: String) -> serde_json::Value {
        serde_json::json!({"decision": "deny", "reason": _reason})
    }
    pub fn record(_tool: String, _decision: serde_json::Value) -> serde_json::Value {
        record_event(format!("{_tool}"), _decision.clone());
        serde_json::json!({"recorded": true})
    }
    pub fn Audit() -> Vec<serde_json::Value> {
        events_lock().clone()
    }
}

impl ruleDecision {
    pub fn consider(_tool: String, _input: serde_json::Value) -> serde_json::Value {
        Guard::preToolUse(_tool, _input)
    }
}

    pub fn New() -> serde_json::Value {
        serde_json::json!({"guard": "ready", "events": 0})
    }

    pub fn NewWithInterceptor(_ic: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"guard": "ready", "interceptor": _ic})
    }

    pub fn NewTargetOnly(_ic: Option<Box<serde_json::Value>>) -> serde_json::Value {
        serde_json::json!({"guard": "target_only", "interceptor": _ic.map(|b| *b).unwrap_or(serde_json::Value::Null)})
    }

    pub fn newGuard(_ic: Option<Box<serde_json::Value>>) -> serde_json::Value {
        NewTargetOnly(_ic)
    }

    pub fn toolAuditCommand(_ev: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"audit": _ev, "at": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64})
    }

    pub fn actionRank(_action: String) -> serde_json::Value {
        let r = match _action.as_str() { "allow" => 0, "ask" => 1, "deny" => 2, _ => 3 };
        serde_json::json!(r)
    }

    pub fn TargetBlockMessage(_res: serde_json::Value) -> serde_json::Value {
        serde_json::json!(format!("target blocked: {}", jstr(&_res, "reason")))
    }

    pub fn systemBlockMessage(_reason: String) -> serde_json::Value {
        serde_json::json!(format!("blocked by system policy: {_reason}"))
    }

    pub fn BlockMessage(_res: serde_json::Value) -> serde_json::Value {
        TargetBlockMessage(_res)
    }

    pub fn capBlockReason(_s: String) -> serde_json::Value {
        let mut c = _s.chars().take(200).collect::<String>();
        if c.is_empty() { c = "blocked".to_string(); }
        serde_json::json!(c)
    }

pub const targetPasses: i64 = 3;
pub const maxBlockReasonRunes: i64 = 4000;
// var in struct - package-level var, see Go source
// var in struct - package-level var, see Go source
// var d ruleDecision - package-level var, see Go source
// var unpinned []intercept.TargetRequest - package-level var, see Go source
// var res intercept.TargetResult - package-level var, see Go source
// var ask *intercept.Decision - package-level var, see Go source
// var targetGuidance = - package-level var, see Go source
// var reBlocked = - package-level var, see Go source

#[cfg(test)]
mod tests {
    use super::*;

    // The gate config is a process-global; the gate-mutating tests hold this
    // mutex so parallel test threads never interleave setGate/preToolUse.
    static TEST_GATE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn reset_gate() {
        *gate_lock() = serde_json::json!({"deny_tools": [], "deny_patterns": []});
    }

    #[test]
    fn rm_rf_variant_is_caught() {
        let _g = TEST_GATE_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_gate();
        // Every static pattern must have compiled.
        assert_eq!(staticPatterns().len(), DESTRUCTIVE_PATTERNS.len());
        for cmd in ["rm -rf /", "RM -FR /", "rm -Rf /*", "rm -r -f ~/*", "rm --recursive --force $HOME", "rm -fr /"] {
            let d = Guard::preToolUse("bash".into(), serde_json::json!(cmd));
            assert_eq!(jstr(&d, "decision"), "deny", "expected deny for {cmd}: {d}");
            assert!(jstr(&d, "reason").contains("destructive"), "reason: {}", jstr(&d, "reason"));
            assert!(!jstr(&d, "matched").is_empty(), "matched should name the pattern: {d}");
        }
        reset_gate();
    }

    #[test]
    fn benign_command_is_allowed() {
        let _g = TEST_GATE_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_gate();
        for cmd in ["ls -la", "cargo build --release", "rm -r ./build", "rm /tmp/scratch.txt", "chmod -R 700 ~/.ssh", "curl https://example.com > out.json", "git push origin feature/x", "cat report.md | grep TODO"] {
            let d = Guard::preToolUse("bash".into(), serde_json::json!(cmd));
            assert_eq!(d.get("decision").and_then(|v| v.as_str()), Some("allow"), "expected allow for {cmd}: {d}");
        }
        reset_gate();
    }

    #[test]
    fn configured_denylist_is_respected() {
        let _g = TEST_GATE_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_gate();
        // Tool denylist (pre-existing shape, now with "matched").
        Guard::setGate(serde_json::json!({"deny_tools": ["wipe_disk"], "deny_patterns": []}));
        let d = Guard::preToolUse("wipe_disk".into(), serde_json::json!({"quiet": true}));
        assert_eq!(jstr(&d, "decision"), "deny");
        assert_eq!(jstr(&d, "reason"), "tool denylisted");
        assert_eq!(jstr(&d, "matched"), "wipe_disk");
        // Configured regex denylist.
        Guard::setGate(serde_json::json!({"deny_tools": [], "deny_patterns": ["DROP\\s+TABLE"]}));
        let d = Guard::preToolUse("bash".into(), serde_json::json!("psql -c 'drop table users'"));
        assert_eq!(jstr(&d, "decision"), "deny", "config deny_patterns should fire: {d}");
        assert_eq!(jstr(&d, "matched"), "DROP\\s+TABLE");
        // A bad configured regex yields a truthful config error, not a panic.
        Guard::setGate(serde_json::json!({"deny_tools": [], "deny_patterns": ["[unclosed"]}));
        let d = Guard::preToolUse("bash".into(), serde_json::json!("ls"));
        assert_eq!(jstr(&d, "decision"), "deny");
        assert_eq!(d.get("config_error").and_then(|v| v.as_bool()), Some(true));
        assert!(jstr(&d, "reason").contains("invalid deny pattern"), "reason: {}", jstr(&d, "reason"));
        reset_gate();
    }

    #[test]
    fn force_push_is_caught() {
        let _g = TEST_GATE_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_gate();
        for cmd in ["git push --force origin main", "git push -f origin master", "git push --force-with-lease origin main", "git push origin main --force", "git push origin +main"] {
            let d = Guard::preToolUse("bash".into(), serde_json::json!(cmd));
            assert_eq!(jstr(&d, "decision"), "deny", "expected deny for {cmd}: {d}");
            assert!(jstr(&d, "matched").contains("git push"), "matched: {}", jstr(&d, "matched"));
        }
        // A plain push to a feature branch stays allowed.
        let d = Guard::preToolUse("bash".into(), serde_json::json!("git push origin feature/x"));
        assert_eq!(jstr(&d, "decision"), "allow");
        reset_gate();
    }
}

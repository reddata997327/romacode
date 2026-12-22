// Ported from `db/testpg.go` (33 Go LOC).
// STATUS: real implementation (psql subprocess probe). The SQLite runtime
// keeps PostgreSQL optional: when no DSN or no `psql` client is available the
// two helpers keep the historical {"skip": true, ...} shape; when a PostgreSQL
// is actually configured (ROMA_PG_DSN, the Roma_PG_* env family, or the
// config file's database.dsn — `config::postgres_dsn`) AND psql runs, they
// probe it with `SELECT 1` (short timeout, same subprocess pattern the
// server's memory module uses) and report {"ok": true|false, ...}.
//!
//! Credential safety: the JSON never echoes the DSN, the password, or the
//  userinfo — only `dsn-host-only` (scheme://host:port/db) and, when a probe
//  error is reported, the message is scrubbed of the password and the raw DSN.

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};

/// Go interface `skipper` ported as a data placeholder; method set:
///   Helper()
///   Skip(args ...any)
///   Skipf(format string, args ...any)
#[derive(Debug, Clone, Default)]
pub struct skipper { pub _iface: () }

/// SkipPGUnavailable probes the configured PostgreSQL when one is reachable.
pub fn SkipPGUnavailable(_t: serde_json::Value) -> serde_json::Value {
    probe()
}

/// SkipNoPG is the same probe under the historical no-PG name.
pub fn SkipNoPG(_t: serde_json::Value) -> serde_json::Value {
    probe()
}

/// The shared probe: resolve a DSN, find psql, run `SELECT 1`.
fn probe() -> serde_json::Value {
    let Some(dsn) = resolve_dsn() else {
        return serde_json::json!({
            "skip": true,
            "reason": "no PostgreSQL DSN: set ROMA_PG_DSN (or Roma_PG_DSN, Roma_PG_HOST/USER/PASSWORD/DBNAME, or the config file database.dsn)"
        });
    };
    let host_only = dsn_host_only(&dsn);
    let Some(program) = find_psql() else {
        return serde_json::json!({
            "skip": true,
            "reason": "psql client not found on PATH (install the PostgreSQL client or set ROMACODE_PSQL)",
            "dsn-host-only": host_only,
        });
    };
    let started = std::time::Instant::now();
    match psql_select_one(&program, &dsn) {
        Ok(()) => serde_json::json!({
            "ok": true,
            "dsn-host-only": host_only,
            "psql": program,
            "latency_ms": started.elapsed().as_millis() as i64,
        }),
        Err(e) => serde_json::json!({
            "ok": false,
            "dsn-host-only": host_only,
            "psql": program,
            "error": scrub_secrets(&dsn, &e),
        }),
    }
}

/// resolve_dsn: ROMA_PG_DSN first (this runtime's spelling), then the Go
/// precedence chain `config::postgres_dsn` implements (Roma_PG_DSN, the
/// Roma_PG_HOST/USER/PASSWORD/DBNAME family, the config file database fields).
fn resolve_dsn() -> Option<String> {
    for name in ["ROMA_PG_DSN", "Roma_PG_DSN"] {
        if let Ok(v) = std::env::var(name) {
            let v = v.trim().to_string();
            if !v.is_empty() {
                return Some(v);
            }
        }
    }
    romacode_config::config::postgres_dsn().ok().map(|(dsn, _source)| dsn)
}

/// find_psql: ROMACODE_PSQL wins (memory.rs parity), else the first `psql`
/// on PATH. Returns the program name/path, None when nothing looks runnable.
fn find_psql() -> Option<String> {
    if let Ok(p) = std::env::var("ROMACODE_PSQL") {
        let p = p.trim().to_string();
        if !p.is_empty() {
            return Some(p);
        }
    }
    let path = std::env::var("PATH").unwrap_or_default();
    for dir in path.split(':').filter(|d| !d.is_empty()) {
        let candidate = std::path::Path::new(dir).join("psql");
        if candidate.is_file() {
            return Some(candidate.to_string_lossy().into_owned());
        }
    }
    None
}

/// psql_select_one runs `SELECT 1` and requires the literal `1` back.
fn psql_select_one(program: &str, dsn: &str) -> Result<(), String> {
    match psql(program, dsn, "SELECT 1;", std::time::Duration::from_secs(5)) {
        Ok(out) if out == "1" => Ok(()),
        Ok(out) => Err(format!("unexpected psql output {:?}", out)),
        Err(e) => Err(e),
    }
}

/// Runs `sql` through `psql` (short timeout, kill on overrun) and returns the
/// trimmed stdout (unaligned, no headers). The DSN is handed over through the
/// environment so a password never shows in the process list (memory.rs
/// connection() parity, std-only).
fn psql(program: &str, dsn: &str, sql: &str, timeout: std::time::Duration) -> Result<String, String> {
    use std::io::{Read, Write};
    use std::process::{Command, Stdio};

    let mut cmd = Command::new(program);
    cmd.args(["-X", "-q", "-t", "-A", "-v", "ON_ERROR_STOP=1", "-f", "-"])
        .env("PGCONNECT_TIMEOUT", "5")
        .env("PGOPTIONS", "-c client_min_messages=warning")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    connection(&mut cmd, dsn);
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("cannot run psql ({e}); install the PostgreSQL client or set ROMACODE_PSQL"))?;
    let mut stdin = child.stdin.take().ok_or("psql has no stdin")?;
    let script = format!("set standard_conforming_strings = on;\n{sql}\n");
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(script.as_bytes());
    });
    let reader = |pipe: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            if let Some(mut pipe) = pipe {
                let _ = pipe.read_to_end(&mut bytes);
            }
            String::from_utf8_lossy(&bytes).into_owned()
        })
    };
    let out = reader(child.stdout.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
    let err = reader(child.stderr.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
    let started = std::time::Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() > timeout => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("PostgreSQL did not answer in time".to_string());
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(20)),
            Err(e) => return Err(format!("psql failed: {e}")),
        }
    };
    let _ = writer.join();
    let stdout = out.join().unwrap_or_default();
    let stderr = err.join().unwrap_or_default();
    if status.success() {
        Ok(stdout.trim().to_string())
    } else {
        let message: String = stderr.trim().chars().take(400).collect();
        Err(if message.is_empty() { "psql failed".to_string() } else { message })
    }
}

fn pct_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(byte) = u8::from_str_radix(hex, 16) {
                    out.push(byte);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Hands the DSN to `psql` through its environment: a URL form is split into
/// PG* variables, a `key=value` connection string is passed as the argument.
fn connection(cmd: &mut std::process::Command, dsn: &str) {
    let Some(rest) = dsn.strip_prefix("postgresql://").or_else(|| dsn.strip_prefix("postgres://")) else {
        cmd.arg(dsn);
        return;
    };
    let (main, query) = rest.split_once('?').unwrap_or((rest, ""));
    let (authority, database) = main.split_once('/').unwrap_or((main, ""));
    let (auth, hostport) = match authority.rsplit_once('@') {
        Some((auth, hostport)) => (Some(auth), hostport),
        None => (None, authority),
    };
    if let Some(auth) = auth {
        let (user, password) = auth.split_once(':').map_or((auth, None), |(u, p)| (u, Some(p)));
        if !user.is_empty() {
            cmd.env("PGUSER", pct_decode(user));
        }
        if let Some(password) = password {
            cmd.env("PGPASSWORD", pct_decode(password));
        }
    }
    let (host, port) = if let Some(inner) = hostport.strip_prefix('[') {
        match inner.split_once(']') {
            Some((host, tail)) => (host.to_string(), tail.strip_prefix(':').unwrap_or("").to_string()),
            None => (inner.to_string(), String::new()),
        }
    } else if hostport.contains(',') {
        (hostport.to_string(), String::new())
    } else {
        match hostport.rsplit_once(':') {
            Some((host, port)) => (host.to_string(), port.to_string()),
            None => (hostport.to_string(), String::new()),
        }
    };
    if !host.is_empty() {
        cmd.env("PGHOST", pct_decode(&host));
    }
    if !port.is_empty() {
        cmd.env("PGPORT", port);
    }
    if !database.is_empty() {
        cmd.env("PGDATABASE", pct_decode(database));
    }
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        let value = pct_decode(value);
        match key {
            "sslmode" => cmd.env("PGSSLMODE", value),
            "sslrootcert" => cmd.env("PGSSLROOTCERT", value),
            "sslcert" => cmd.env("PGSSLCERT", value),
            "sslkey" => cmd.env("PGSSLKEY", value),
            "connect_timeout" => cmd.env("PGCONNECT_TIMEOUT", value),
            "application_name" => cmd.env("PGAPPNAME", value),
            "host" => cmd.env("PGHOST", value),
            "port" => cmd.env("PGPORT", value),
            "user" => cmd.env("PGUSER", value),
            "password" => cmd.env("PGPASSWORD", value),
            "dbname" => cmd.env("PGDATABASE", value),
            _ => &mut *cmd,
        };
    }
}

/// The password of a DSN, when it carries one (URL userinfo — percent-decoded —
/// or the keyword form's password= token). Only used to scrub probe errors.
fn dsn_password(dsn: &str) -> Option<String> {
    let Some(rest) = dsn.strip_prefix("postgresql://").or_else(|| dsn.strip_prefix("postgres://")) else {
        // keyword form: scan the space-separated tokens for a password.
        for token in dsn.split_whitespace() {
            if let Some(v) = token.strip_prefix("password=").filter(|v| !v.is_empty()) {
                return Some(pct_decode(v));
            }
            if let Some(v) = token.strip_prefix("sslpassword=").filter(|v| !v.is_empty()) {
                return Some(pct_decode(v));
            }
        }
        return None;
    };
    let main = rest.split_once('?').map_or(rest, |(m, _)| m);
    let authority = main.split_once('/').map_or(main, |(a, _)| a);
    let auth = authority.rsplit_once('@').map(|(a, _)| a)?;
    let password = auth.split_once(':').map(|(_, p)| p)?;
    let password = pct_decode(password);
    (!password.is_empty()).then_some(password)
}

/// Scrubs a probe error message of the DSN's password and of the raw DSN
/// itself (psql sometimes quotes the connection string back), then caps it.
fn scrub_secrets(dsn: &str, message: &str) -> String {
    let mut out = message.to_string();
    // the raw DSN first (its password is inside it), then any bare password
    out = out.replace(dsn, "<dsn>");
    if let Some(pw) = dsn_password(dsn) {
        out = out.replace(&pw, "****");
    }
    out.chars().take(400).collect()
}

/// dsn-host-only: the DSN with every credential removed — for a URL the
/// scheme://host:port/db (userinfo and query dropped), for the keyword form
/// host:port/dbname built from its tokens.
fn dsn_host_only(dsn: &str) -> String {
    let Some(rest) = dsn.strip_prefix("postgresql://").or_else(|| dsn.strip_prefix("postgres://")) else {
        let mut host = String::new();
        let mut port = String::new();
        let mut dbname = String::new();
        for token in dsn.split_whitespace() {
            if let Some(v) = token.strip_prefix("host=") { host = v.to_string(); }
            if let Some(v) = token.strip_prefix("port=") { port = v.to_string(); }
            if let Some(v) = token.strip_prefix("dbname=") { dbname = v.to_string(); }
        }
        if host.is_empty() {
            return "<keyword-dsn, host not stated>".to_string();
        }
        let port = if port.is_empty() { "5432".to_string() } else { port };
        return if dbname.is_empty() { format!("{host}:{port}") } else { format!("{host}:{port}/{dbname}") };
    };
    let (scheme, _) = dsn.split_once("://").unwrap_or(("postgres", ""));
    let (main, _query) = rest.split_once('?').unwrap_or((rest, ""));
    let (authority, database) = main.split_once('/').unwrap_or((main, ""));
    // drop userinfo: everything before the last '@' of the authority
    let hostport = match authority.rsplit_once('@') {
        Some((_, hp)) => hp,
        None => authority,
    };
    let database = database.split('/').next().unwrap_or(database); // multi-host form keeps only the first
    if database.is_empty() {
        format!("{scheme}://{hostport}")
    } else {
        format!("{scheme}://{hostport}/{database}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_only_never_carries_credentials() {
        assert_eq!(dsn_host_only("postgres://u:p%40s@127.0.0.1:5432/roma?sslmode=require"), "postgres://127.0.0.1:5432/roma");
        assert_eq!(dsn_host_only("postgresql://u@db.internal/romacode"), "postgresql://db.internal/romacode");
        assert_eq!(dsn_host_only("postgres://db.internal:5433"), "postgres://db.internal:5433");
        assert_eq!(dsn_host_only("host=db.internal port=5433 password=hunter2 dbname=roma"), "db.internal:5433/roma");
        assert_eq!(dsn_host_only("host=pg port=5432"), "pg:5432");
        assert_eq!(dsn_host_only("password=hunter2"), "<keyword-dsn, host not stated>");
        for d in [
            "postgres://u:hunter2@127.0.0.1:5432/roma?sslmode=require",
            "host=pg password=hunter2 dbname=roma",
        ] {
            let h = dsn_host_only(d);
            assert!(!h.contains("hunter2"), "{h}");
        }
    }

    #[test]
    fn scrub_removes_password_and_raw_dsn() {
        let dsn = "postgres://svc:s3cret@127.0.0.1:5432/roma";
        let msg = format!("connection to {dsn} failed: password authentication failed for svc:s3cret");
        let scrubbed = scrub_secrets(dsn, &msg);
        assert!(!scrubbed.contains("s3cret"), "{scrubbed}");
        assert!(!scrubbed.contains(dsn), "{scrubbed}");
        assert!(scrubbed.contains("<dsn>"), "{scrubbed}");
        assert!(scrubbed.contains("svc:****"), "{scrubbed}");
    }

    #[test]
    fn dsn_password_extraction() {
        assert_eq!(dsn_password("postgres://u:p%40s@h/db").as_deref(), Some("p@s"));
        assert_eq!(dsn_password("postgres://u@h/db"), None);
        assert_eq!(dsn_password("host=h password=hunter2 dbname=d").as_deref(), Some("hunter2"));
        assert_eq!(dsn_password("host=h"), None);
    }
}

// ---- shared real helpers (part3 files) ------------------------------------
pub fn trunc_utf8(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes { return s.to_string(); }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) { end -= 1; }
    s[..end].to_string()
}

pub fn hex_decode(s: &str) -> Vec<u8> {
    let s = s.trim();
    let s = s.strip_prefix("0x").unwrap_or(s);
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        let hi = (b[i] as char).to_digit(16);
        let lo = (b[i + 1] as char).to_digit(16);
        match (hi, lo) {
            (Some(h), Some(l)) => out.push(((h << 4) | l) as u8),
            _ => break,
        }
        i += 2;
    }
    out
}

pub fn hex_encode(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

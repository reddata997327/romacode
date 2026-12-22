// Ported from `config/config.go` (476 Go LOC).
// STATUS: real implementation (live boot path).
//! Runtime configuration: JSON file (`config.json`) with environment overrides.

use serde::Deserialize;
use std::path::{Path, PathBuf};

/// Database is the PostgreSQL connection config (kept for parity; the local
/// runtime store is SQLite, opened by `db::db::Store::open`).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Database {
    #[serde(default)]
    pub dsn: String,
    #[serde(default)]
    pub host: String,
    #[serde(default)]
    pub port: i64,
    #[serde(default)]
    pub user: String,
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub dbname: String,
    #[serde(default)]
    pub sslmode: String,
}

/// Config is the on-disk config file shape.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub database: Database,
    #[serde(default)]
    pub skill_dir: String,
    #[serde(default)]
    pub task_user_agents: serde_json::Value,
}

/// BaseDir anchors all runtime artifacts: the directory of the running binary.
pub fn base_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .filter(|d| d.exists())
        .unwrap_or_else(|| PathBuf::from("."))
}

/// KeyDir holds jwt.key / secret.key: Roma_JWT_KEY_DIR or the base dir.
pub fn key_dir() -> PathBuf {
    let dir = std::env::var("Roma_JWT_KEY_DIR")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| base_dir().to_string_lossy().to_string());
    std::fs::create_dir_all(&dir).ok();
    std::fs::canonicalize(&dir).unwrap_or_else(|_| PathBuf::from(dir))
}

/// Path returns the config file path: env Roma_CONFIG > ./config.json >
/// config.json next to the executable.
pub fn path() -> PathBuf {
    if let Ok(v) = std::env::var("Roma_CONFIG") {
        let v = v.trim().to_string();
        if !v.is_empty() {
            return PathBuf::from(v);
        }
    }
    let mut candidates = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("config.json"));
    }
    candidates.push(base_dir().join("config.json"));
    for c in &candidates {
        if c.exists() {
            return c.clone();
        }
    }
    candidates.remove(0)
}

/// Load reads and parses the config file. Missing file => default Config.
pub fn load() -> crate::Result<Config> {
    let p = path();
    match std::fs::read(&p) {
        Err(_) => Ok(Config::default()),
        Ok(bytes) => {
            let cfg: Config = serde_json::from_slice(&bytes)
                .map_err(|e| crate::RomaError(format!("parse config file {}: {e}", p.display())))?;
            Ok(cfg)
        }
    }
}

/// SkillDir returns the skill root (env Roma_SKILL_DIR > config skill_dir >
/// BaseDir()/skills), created if missing.
pub fn skill_dir() -> crate::Result<PathBuf> {
    let d = match std::env::var("Roma_SKILL_DIR").ok().filter(|v| !v.trim().is_empty()) {
        Some(v) => PathBuf::from(v),
        None => {
            let c = load()?;
            match c.skill_dir.trim() {
                "" => base_dir().join("skills"),
                v => PathBuf::from(v),
            }
        }
    };
    std::fs::create_dir_all(&d)?;
    Ok(std::fs::canonicalize(&d).unwrap_or(d))
}

/// PostgresDSN resolves the PostgreSQL connection string with the Go
/// precedence (env Roma_PG_DSN > component env > config file). The local
/// runtime store is SQLite; this stays for PostgreSQL deployment parity.
pub fn postgres_dsn() -> crate::Result<(String, String)> {
    if let Ok(v) = std::env::var("Roma_PG_DSN") {
        let v = v.trim().to_string();
        if !v.is_empty() {
            return Ok((v, "environment variable Roma_PG_DSN".into()));
        }
    }
    if let Some(r) = postgres_dsn_from_env() {
        return r;
    }
    let c = load()?;
    let db = &c.database;
    let p = path();
    if !db.dsn.trim().is_empty() {
        return Ok((db.dsn.clone(), format!("config file {} (database.dsn)", p.display())));
    }
    if !db.host.is_empty() || !db.dbname.is_empty() || !db.user.is_empty() {
        return Ok((build_dsn(db), format!("config file {} (database fields)", p.display())));
    }
    Err(crate::RomaError(format!(
        "no database config found: Roma_PG_DSN is not set, Roma_PG_HOST/USER/PASSWORD/DBNAME are not set, and config file {} provides no database (dsn or host/user/dbname)",
        p.display()
    )))
}

fn postgres_dsn_from_env() -> Option<crate::Result<(String, String)>> {
    let host = std::env::var("Roma_PG_HOST").unwrap_or_default();
    let user = std::env::var("Roma_PG_USER").unwrap_or_default();
    let password = std::env::var("Roma_PG_PASSWORD").unwrap_or_default();
    let dbname = std::env::var("Roma_PG_DBNAME").unwrap_or_default();
    let port_s = std::env::var("Roma_PG_PORT").unwrap_or_default();
    let ssl = std::env::var("Roma_PG_SSLMODE").unwrap_or_default();
    if host.trim().is_empty() && user.trim().is_empty() && password.is_empty()
        && dbname.trim().is_empty() && port_s.trim().is_empty() && ssl.trim().is_empty() {
        return None;
    }
    let mut port = 0i64;
    if !port_s.trim().is_empty() {
        match port_s.trim().parse::<i64>() {
            Ok(n) if n > 0 && n <= 65535 => port = n,
            _ => {
                return Some(Err(crate::RomaError(format!(
                    "Roma_PG_PORT {port_s:?} is not a TCP port"
                ))))
            }
        }
    }
    let dsn = build_dsn(&Database {
        host, port, user, password, dbname, sslmode: ssl, dsn: String::new(),
    });
    Some(Ok((
        dsn,
        "environment variables Roma_PG_HOST/USER/PASSWORD/DBNAME".into(),
    )))
}

fn build_dsn(d: &Database) -> String {
    let host = if d.host.is_empty() { "127.0.0.1".to_string() } else {
        d.host.trim_matches(|c| c == '[' || c == ']').to_string()
    };
    let port = if d.port == 0 { 5432 } else { d.port };
    let ssl = if d.sslmode.is_empty() { "disable".to_string() } else { d.sslmode.clone() };
    let mut auth = String::new();
    if !d.user.is_empty() {
        auth = d.user.clone();
        if !d.password.is_empty() {
            auth = format!("{}:{}", auth, urlencode(&d.password));
        }
        auth = format!("{auth}@");
    }
    format!("postgres://{auth}{host}:{port}/{}?sslmode={}", urlencode(&d.dbname), ssl)
}

fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Redact is a log-safe view of a DSN: masks userinfo passwords and secret
/// query parameters (`password`, `sslpassword`, `token`, `api_key`, ...).
pub fn redact(dsn: &str) -> String {
    if dsn.is_empty() {
        return dsn.to_string();
    }
    let lower = dsn.to_lowercase();
    if lower.starts_with("postgres://") || lower.starts_with("postgresql://") {
        let (auth_part, rest) = match dsn.find("://") {
            Some(i) => (&dsn[..i + 3], &dsn[i + 3..]),
            None => return dsn.to_string(),
        };
        let masked = if let Some(at) = rest.find('@') {
            let userinfo = &rest[..at];
            match userinfo.rfind(':') {
                Some(c) => format!("{auth_part}{}:****{}", &userinfo[..c], &rest[at..]),
                None => dsn.to_string(),
            }
        } else {
            dsn.to_string()
        };
        let secret_keys = ["password", "sslpassword", "token", "api_key", "apikey",
            "secret", "auth_token", "access_token", "refresh_token", "id_token", "client_secret"];
        if let Some(q) = masked.find('?') {
            let (base, query) = masked.split_at(q);
            let mut out_q = String::new();
            for (i, kv) in query[1..].split('&').enumerate() {
                if i > 0 { out_q.push('&'); }
                match kv.split_once('=') {
                    Some((k, _)) if secret_keys.iter().any(|s| k.eq_ignore_ascii_case(s)) => {
                        out_q.push_str(&format!("{k}=****"));
                    }
                    _ => out_q.push_str(kv),
                }
            }
            return format!("{base}?{out_q}");
        }
        return masked;
    }
    // keyword form: password=... / sslpassword=...
    let re = regex::Regex::new(r"(?i)\b((?:ssl)?password)\s*=\s*").unwrap();
    let mut out = String::new();
    let mut last = 0usize;
    for m in re.find_iter(dsn) {
        out.push_str(&dsn[last..m.start()]);
        let key = &dsn[m.start()..m.end()];
        let key_name = key.trim_end_matches(|c: char| c.is_whitespace() || c == '=');
        let key_name = key_name.rsplit(|c: char| c.is_whitespace()).next().unwrap_or(key_name);
        out.push_str(&format!("{}=****", key_name.to_lowercase()));
        let rest = &dsn[m.end()..];
        let end = rest.find(|c: char| c.is_whitespace()).map(|i| m.end() + i).unwrap_or(dsn.len());
        last = end;
    }
    out.push_str(&dsn[last..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn redact_masks_userinfo_password() {
        let d = "postgres://user:secret@127.0.0.1:5432/roma?sslmode=disable";
        let r = redact(d);
        assert!(r.contains("user:****"), "got {r}");
        assert!(!r.contains("secret"), "got {r}");
    }
    #[test]
    fn redact_masks_keyword_password() {
        let r = redact("host=127.0.0.1 password=hunter2 dbname=roma");
        assert!(r.contains("password=****"), "got {r}");
        assert!(!r.contains("hunter2"), "got {r}");
    }
}

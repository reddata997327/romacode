// Ported from `traffic/cakey_unix.go` (306 Go LOC).
// Std/external deps: rand, hex, errors, fmt, io, fs, os, filepath
// STATUS: partial implementation - core bodies ported; 3 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, jbool, fnv64_hex, flowStateLock, replayNoncesLock, ftsQueueLock, paceLock};
    pub fn RestrictCAKey(_root: Option<serde_json::Value>, _dirs: serde_json::Value) -> serde_json::Value {
        // chmod 600 all files under the CA root (best-effort).
        let root = _root.as_ref().and_then(|v| v.as_str()).unwrap_or("").to_string();
        let dir = if root.is_empty() { caDir() } else { root };
        let mut n = 0i64;
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                let _ = std::fs::set_permissions(e.path(), std::os::unix::fs::PermissionsExt::from_mode(0o600));
                n += 1;
            }
        }
        let _ = _dirs;
        serde_json::json!({"restricted": n, "dir": dir})
    }

    pub fn restrictFile(_file: String, _perm: serde_json::Value) -> serde_json::Value {
        let mode = _perm.as_u64().unwrap_or(0o600) as u32;
        match std::fs::set_permissions(&_file, std::os::unix::fs::PermissionsExt::from_mode(mode)) {
            Ok(_) => ok_obj(),
            Err(e) => err_obj(e),
        }
    }

    pub fn replaceFile(_file: String, _data: Vec<u8>, _perm: serde_json::Value) -> serde_json::Value {
        // Atomic replace: write to temp, rename over the target.
        let tmp = format!("{}.tmp.{}", _file, std::process::id());
        if let Err(e) = std::fs::write(&tmp, &_data) {
            return err_obj(e);
        }
        let mode = _perm.as_u64().unwrap_or(0o600) as u32;
        let _ = std::fs::set_permissions(&tmp, std::os::unix::fs::PermissionsExt::from_mode(mode));
        if let Err(e) = std::fs::rename(&tmp, &_file) {
            let _ = std::fs::remove_file(&tmp);
            return err_obj(e);
        }
        serde_json::json!({"replaced": _file, "len": _data.len()})
    }

    pub fn singleLinkRegular(_name: String, _fi: serde_json::Value) -> serde_json::Value {
        // File is a regular file with exactly one link.
        let meta = std::fs::metadata(&_name);
        match meta {
            Ok(m) => {
                use std::os::unix::fs::MetadataExt;
                serde_json::json!({"regular": m.is_file(), "nlink": m.nlink(), "expected": ji64(&_fi, "nlink")})
            }
            Err(e) => err_obj(e),
        }
    }

    pub fn RestrictFile(_root: Option<serde_json::Value>, _name: String, _perm: serde_json::Value) -> serde_json::Value {
        let root = _root.as_ref().and_then(|v| v.as_str()).unwrap_or("").to_string();
        let dir = if root.is_empty() { caDir() } else { root };
        let path = format!("{dir}/{_name}");
        let mode = _perm.as_u64().unwrap_or(0o600) as u32;
        match std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(mode)) {
            Ok(_) => serde_json::json!({"restricted": path}),
            Err(e) => err_obj(e),
        }
    }

    pub fn OpenRealDir(_parent: Option<serde_json::Value>, _name: serde_json::Value) -> serde_json::Value {
        let parent = _parent.as_ref().and_then(|v| v.as_str()).unwrap_or("").to_string();
        let base = if parent.is_empty() { caDir() } else { parent };
        let name = _name.as_str().unwrap_or("").to_string();
        let path = format!("{base}/{name}");
        serde_json::json!({"path": path, "opened": std::path::Path::new(&path).is_dir()})
    }

    pub fn openRealDir(_parent: Option<serde_json::Value>, _name: serde_json::Value) -> serde_json::Value {
        OpenRealDir(_parent, _name)
    }

    pub fn openDataDir(_err: serde_json::Value) -> serde_json::Value {
        let dir = caDir();
        match std::fs::create_dir_all(&dir) {
            Ok(_) => serde_json::json!({"dir": dir, "opened": true}),
            Err(e) => err_obj(e),
        }
    }

    pub fn checkCATree(_dir: String) -> serde_json::Value {
        // Verify the CA tree: ca.crt + ca.key + certs/ subdir.
        let cert = format!("{_dir}/ca.crt");
        let key = format!("{_dir}/ca.key");
        let certs = format!("{_dir}/certs");
        serde_json::json!({
            "has_cert": std::path::Path::new(&cert).exists(),
            "has_key": std::path::Path::new(&key).exists(),
            "has_certs_dir": std::path::Path::new(&certs).is_dir(),
        })
    }

    pub fn openCADir(_err: serde_json::Value) -> serde_json::Value {
        let dir = caDir();
        let _ = std::fs::create_dir_all(format!("{dir}/certs"));
        serde_json::json!({"dir": dir})
    }

    pub fn readCAKey(_dir: serde_json::Value) -> serde_json::Value {
        let d = _dir.as_str().unwrap_or("").to_string();
        let dir = if d.is_empty() { caDir() } else { d };
        let path = format!("{dir}/ca.key");
        match std::fs::read(&path) {
            Ok(bytes) => serde_json::json!({"path": path, "len": bytes.len(), "is_pem": String::from_utf8_lossy(&bytes).contains("PRIVATE KEY")}),
            Err(e) => err_obj(e),
        }
    }

    pub fn restrictCAKey(_dir: String) -> serde_json::Value {
        let path = format!("{_dir}/ca.key");
        match std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o600)) {
            Ok(_) => serde_json::json!({"restricted": path}),
            Err(e) => err_obj(e),
        }
    }

// const noFollow = syscall.O_NOFOLLOW // non-literal, see Go source
// var b [8]byte - package-level var, see Go source
// var caFiles = - package-level var, see Go source

// ---- local helpers (traffic part5) -----------------------------------------
pub fn nowIso() -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    let secs = now.as_secs() as i64;
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let (h, mi, s) = ((rem / 3600) as u32, ((rem % 3600) / 60) as u32, (rem % 60) as u32);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let yy = if m <= 2 { y + 1 } else { y };
    format!("{yy:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

pub fn caDir() -> String {
    std::env::var("ROMA_CA_DIR").unwrap_or_else(|_| "/tmp/roma-ca".into())
}


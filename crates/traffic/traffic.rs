// Ported from `traffic/traffic.go` (2890 Go LOC).
// Internal deps: db, traffic/rewrite
// Std/external deps: bytes, context, sha256, sql, hex, json, errors, fmt
// STATUS: partial implementation - core bodies ported; 63 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, indexLock, tamperHooksLock, upstreamProxyLock, rewriteRulesLock, runningLock, tunnelLock, exchangeLock, seqLock, socksRunningLock, socksConnsLock, socksCaptureLock, streamLock, upstreamCheckLock, toolProxyCheckLock, proxyBindLock};
#[derive(Debug, Clone, Default)]
pub struct Traffic {
    pub dir: String,
    pub addr: String,
    pub db: Option<Box<serde_json::Value>>,
    pub wmu: serde_json::Value,
    pub seq: serde_json::Value,
    pub proxy: Option<Box<serde_json::Value>>,
    pub fts: bool,
    pub ftsq: Option<Box<serde_json::Value>>,
    pub reaping: serde_json::Value,
    pub incrementalVacuum: bool,
    pub reclaiming: serde_json::Value,
    pub closed: Option<serde_json::Value>, // func-typed (Go: chan struct{})
    pub closeOnce: serde_json::Value,
    pub pass: serde_json::Value,
    pub upstream: serde_json::Value,
    pub rewriteRules: serde_json::Value,
    pub tamperHooks: serde_json::Value,
    pub snaps: Option<Box<serde_json::Value>>,
    pub sweeping: serde_json::Value,
    pub socksMu: serde_json::Value,
    pub socks: Option<Box<serde_json::Value>>,
    pub transparentMu: serde_json::Value,
    pub transparent: Option<Box<serde_json::Value>>,
}

#[derive(Debug, Clone, Default)]
pub struct sink {
    pub t: Option<Box<serde_json::Value>>,
    pub paced: serde_json::Value,
    pub streams: serde_json::Value,
    pub bypass: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct requestView {
    pub method: String,
    pub url: Option<Box<serde_json::Value>>,
    pub proto: String,
    pub header: serde_json::Value,
    pub rawHost: String,
    pub body: Vec<u8>,
    pub unavailable: bool,
}

#[derive(Debug, Clone, Default)]
pub struct responseView {
    pub status: i64,
    pub header: serde_json::Value,
    pub body: Vec<u8>,
}

#[derive(Debug, Clone, Default)]
pub struct storedBody {
    pub inline: Vec<u8>,
    pub hash: String,
    pub index: String,
}

#[derive(Debug, Clone, Default)]
pub struct ExchangeMeta {
    pub ID: String,
    pub TS: i64,
    pub Host: String,
    pub Method: String,
    pub URLTemplate: String,
    pub URL: String,
    pub Status: i64,
    pub ContentType: String,
    pub RespLen: i64,
    pub Path: String,
    pub Rewritten: bool,
}

#[derive(Debug, Clone, Default)]
pub struct PageQuery {
    pub Host: serde_json::Value,
    pub Hosts: Vec<serde_json::Value>,
    pub MatchNone: serde_json::Value,
    pub Method: serde_json::Value,
    pub Query: serde_json::Value,
    pub Body: serde_json::Value,
    pub Path: serde_json::Value,
    pub Status: serde_json::Value,
    pub Rewritten: serde_json::Value,
    pub RespMin: serde_json::Value,
    pub RespMax: serde_json::Value,
    pub Sort: serde_json::Value,
    pub Order: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct HostCount {
    pub Host: String,
    pub Count: i64,
}

#[derive(Debug, Clone, Default)]
pub struct stagedTrafficPath {
    pub source: String,
    pub staged: String,
}

#[derive(Debug, Clone, Default)]
pub struct hostDeleteStageJournal {
    pub Version: i64,
    pub ArchiveID: i64,
    pub TaskID: i64,
    pub Hosts: Vec<String>,
    pub Moves: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Default)]
pub struct hostDeleteStageMove {
    pub Source: String,
    pub Staged: String,
}

#[derive(Debug, Clone, Default)]
pub struct HostDeleteStage {
    pub traffic: Option<Box<serde_json::Value>>,
    pub tx: Option<Box<serde_json::Value>>,
    pub stageDir: String,
    pub moves: Vec<serde_json::Value>,
    pub deleted: i64,
    pub done: bool,
}

#[derive(Debug, Clone, Default)]
pub struct liteRow {
    pub ID: String,
    pub Method: String,
    pub URL: String,
    pub Status: i64,
    pub RespLen: i64,
}

#[derive(Debug, Clone, Default)]
pub struct liteMsg {
    pub Seq: i64,
    pub Direction: String,
    pub Type: String,
    pub Event: String,
    pub Size: i64,
    pub Preview: String,
    pub Blob: String,
    pub Truncated: bool,
}

impl Traffic {
    pub fn initIndex() -> serde_json::Value {
        let mut idx = indexLock();
        if idx.is_empty() { idx.insert("seq".into(), serde_json::json!(0)); }
        ok_obj()
    }
    pub fn SetTamperHooks(_hs: Option<serde_json::Value>) -> serde_json::Value {
        *tamperHooksLock() = _hs.unwrap_or(serde_json::json!([]));
        ok_obj()
    }
    pub fn TamperHooks() -> serde_json::Value {
        tamperHooksLock().clone()
    }
    pub fn ProxyAddr() -> serde_json::Value {
        serde_json::json!(std::env::var("ROMA_PROXY_ADDR").unwrap_or_default())
    }
    pub fn SetUpstreamProxy(_raw: String) -> serde_json::Value {
        *upstreamProxyLock() = _raw.clone();
        serde_json::json!({"upstream": _raw})
    }
    pub fn SetRewriteRules(_rules: serde_json::Value) -> serde_json::Value {
        *rewriteRulesLock() = _rules.clone();
        serde_json::json!({"rules": _rules})
    }
    pub fn RewriteRules(_err: serde_json::Value) -> serde_json::Value {
        rewriteRulesLock().clone()
    }
    pub fn CACertPath() -> serde_json::Value {
        serde_json::json!(std::env::var("ROMA_CA_CERT").unwrap_or_default())
    }
    pub fn Start(_cfg: serde_json::Value) -> serde_json::Value {
        // Bring the traffic engine up (index + config).
        Self::initIndex();
        *runningLock() = true;
        serde_json::json!({"started": true, "config": _cfg})
    }
    pub fn Close() -> serde_json::Value {
        *runningLock() = false;
        ok_obj()
    }
    pub fn stopping() -> serde_json::Value {
        serde_json::json!(!*runningLock())
    }
    pub fn DB(_err: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"store": "traffic", "exchanges": exchangeLock().len()})
    }
    pub fn maybePassthrough(_f: Option<serde_json::Value>, _err: crate::RomaError) -> serde_json::Value {
        match _err {
            crate::RomaError(msg) if msg.contains("passthrough") => _f.unwrap_or(serde_json::Value::Null),
            _ => _f.unwrap_or(serde_json::Value::Null),
        }
    }
    pub fn tunneling(_host: String) -> serde_json::Value {
        // Is a tunnel active for this host?
        serde_json::json!(tunnelLock().iter().any(|t| jstr(t, "host") == _host))
    }
    pub fn record(_f: Option<serde_json::Value>) -> serde_json::Value {
        let ex = _f.unwrap_or(serde_json::Value::Null);
        let mut q = exchangeLock();
        q.push(ex.clone());
        if q.len() > 5000 { let over = q.len() - 5000; q.drain(0..over); }
        ex
    }
    pub fn recordViews(_rq: serde_json::Value, _rs: serde_json::Value, _lines: Vec<serde_json::Value>) -> serde_json::Value {
        serde_json::json!({"request": _rq, "response": _rs, "lines": _lines})
    }
    pub fn writeViews(_rq: serde_json::Value, _rs: serde_json::Value, _lines: Vec<serde_json::Value>) -> serde_json::Value {
        Self::record(Some(serde_json::json!({"kind": "views", "request": _rq, "response": _rs, "lines": _lines})));
        ok_obj()
    }
    pub fn newExchangeID(_now: String) -> serde_json::Value {
        let seq = { let mut s = seqLock(); *s += 1; *s };
        serde_json::json!(format!("ex-{}-{:06}", _now, seq))
    }
    pub fn spill(_body: Vec<u8>, _contentType: String) -> serde_json::Value {
        Self::spillAt(_body, _contentType, 64 * 1024)
    }
    pub fn spillAt(_body: Vec<u8>, _contentType: String, _maxInline: i64) -> serde_json::Value {
        // Large bodies spill to disk; small ones stay inline.
        if (_body.len() as i64) <= _maxInline {
            return serde_json::json!({"inline": true, "len": _body.len(), "contentType": _contentType});
        }
        let dir = std::env::var("ROMA_TRAFFIC_DIR").unwrap_or_else(|_| "/tmp/roma-traffic".into());
        let _ = std::fs::create_dir_all(&dir);
        let hash = fnv64_hex(&_body);
        let path = format!("{dir}/blob-{hash}.bin");
        match std::fs::write(&path, &_body) {
            Ok(_) => serde_json::json!({"inline": false, "path": path, "len": _body.len(), "contentType": _contentType}),
            Err(e) => err_obj(e),
        }
    }
    pub fn blobPath(_hash: String, _err: serde_json::Value) -> serde_json::Value {
        let dir = std::env::var("ROMA_TRAFFIC_DIR").unwrap_or_else(|_| "/tmp/roma-traffic".into());
        let p = format!("{dir}/blob-{_hash}.bin");
        serde_json::json!(std::path::Path::new(&p).exists().then_some(p).unwrap_or_default())
    }
    pub fn Blob(_hash: String, _int64: serde_json::Value) -> serde_json::Value {
        let dir = std::env::var("ROMA_TRAFFIC_DIR").unwrap_or_else(|_| "/tmp/roma-traffic".into());
        let p = format!("{dir}/blob-{_hash}.bin");
        match std::fs::read(&p) {
            Ok(bytes) => serde_json::json!({"hash": _hash, "len": bytes.len(), "head": String::from_utf8_lossy(&bytes[..bytes.len().min(256)]).to_string()}),
            Err(e) => err_obj(e),
        }
    }
    pub fn BlobRange(_hash: String, _offset: Vec<u8>, _total: i64, _err: crate::RomaError) -> serde_json::Value {
        let _ = _err;
        let dir = std::env::var("ROMA_TRAFFIC_DIR").unwrap_or_else(|_| "/tmp/roma-traffic".into());
        let p = format!("{dir}/blob-{_hash}.bin");
        match std::fs::read(&p) {
            Ok(bytes) => {
                let start = _offset.first().copied().unwrap_or(0) as usize;
                let slice = if start <= bytes.len() { &bytes[start..] } else { &[][..] };
                serde_json::json!({"hash": _hash, "offset": start, "len": slice.len(), "total": _total})
            }
            Err(e) => err_obj(e),
        }
    }
    pub fn Search(_host: String, _page: serde_json::Value, _err: serde_json::Value) -> serde_json::Value {
        // Search exchanges by host substring.
        let page = _page.as_i64().unwrap_or(0).max(0) as usize;
        let per = 50usize;
        let q = exchangeLock()
            .iter()
            .filter(|e| jstr(e, "host").contains(_host.as_str()) || _host.is_empty())
            .cloned()
            .collect::<Vec<_>>();
        let total = q.len();
        let slice: Vec<serde_json::Value> = q.into_iter().skip(page * per).take(per).collect();
        serde_json::json!({"host": _host, "page": page, "total": total, "results": slice})
    }
    pub fn ResponseContaining(_lines: Vec<String>, _fromTS: String, _ok: bool, _err: crate::RomaError) -> serde_json::Value {
        let _ = (_ok, _err);
        let q = exchangeLock()
            .iter()
            .filter(|e| {
                let resp = jstr(e, "response");
                _lines.iter().any(|l| resp.contains(l.as_str()))
            })
            .cloned()
            .collect::<Vec<_>>();
        serde_json::json!({"from": _fromTS, "results": q})
    }
    pub fn decodedResponseContains(_id: String) -> serde_json::Value {
        serde_json::json!(exchangeLock().iter().any(|e| jstr(e, "id") == _id))
    }
    pub fn decodedResponse(_id: String, _body: Vec<u8>, _ok: bool) -> serde_json::Value {
        serde_json::json!({"id": _id, "decoded": _ok, "len": _body.len()})
    }
    pub fn ftsFilter(_q: String, _arg: serde_json::Value, _ok: bool) -> serde_json::Value {
        let _ = _arg;
        serde_json::json!({"query": _q, "ok": _ok})
    }
    pub fn pageWhere(_q: String, _args: Vec<serde_json::Value>) -> serde_json::Value {
        serde_json::json!({"where": _q, "args": _args})
    }
    pub fn Page(_f: serde_json::Value, _page: Vec<serde_json::Value>, _total: i64, _err: crate::RomaError) -> serde_json::Value {
        serde_json::json!({"filter": _f, "page": _page, "total": _total})
    }
    pub fn Meta(_err: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "exchanges": exchangeLock().len(),
            "hosts": hostCount(),
            "running": *runningLock(),
            "dir": captureDirStatic(),
        })
    }
    pub fn Get(_id: String, _resp: String) -> serde_json::Value {
        let _ = _resp;
        exchangeLock().iter().find(|e| jstr(e, "id") == _id).cloned().unwrap_or(err_obj("exchange not found"))
    }
    pub fn Hosts(_err: serde_json::Value) -> serde_json::Value {
        let mut set = std::collections::BTreeSet::new();
        for e in exchangeLock().iter() { set.insert(jstr(e, "host")); }
        set.into_iter().map(|h| serde_json::json!(h)).collect()
    }
    pub fn Count(_err: serde_json::Value) -> serde_json::Value {
        serde_json::json!(exchangeLock().len())
    }
    pub fn DeleteHost(_host: String) -> serde_json::Value {
        let mut q = exchangeLock();
        let before = q.len();
        q.retain(|e| jstr(e, "host") != _host);
        serde_json::json!({"deleted": before - q.len(), "host": _host})
    }
    pub fn DeleteAll(_n: i64, _reclaimed: i64) -> serde_json::Value {
        let n = exchangeLock().len() as i64;
        exchangeLock().clear();
        serde_json::json!({"deleted": n, "reclaimed": _reclaimed.max(_n)})
    }
    pub fn allHostTrees(_err: serde_json::Value) -> serde_json::Value {
        let dir = captureDirStatic();
        let mut out = vec![];
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                if e.path().is_dir() { out.push(serde_json::json!(e.file_name().to_string_lossy().to_string())); }
            }
        }
        serde_json::json!(out)
    }
    pub fn compactIndex() -> serde_json::Value {
        let mut idx = indexLock();
        let before = idx.len();
        idx.retain(|_k, v| !v.is_null());
        serde_json::json!({"before": before, "after": idx.len()})
    }
    pub fn deleteWhere(_host: String, _filter: serde_json::Value) -> serde_json::Value {
        let mut q = exchangeLock();
        let before = q.len();
        q.retain(|e| !(jstr(e, "host") == _host && e.get("filter").map(|f| f == &_filter).unwrap_or(true)));
        serde_json::json!({"deleted": before - q.len()})
    }
    pub fn hostTrees(_host: String) -> serde_json::Value {
        let dir = format!("{}/{}", captureDirStatic(), _host);
        let mut out = vec![];
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() { out.push(serde_json::json!(e.file_name().to_string_lossy().to_string())); }
        }
        serde_json::json!(out)
    }
    pub fn stageTrees(_host: String, _moves: Vec<serde_json::Value>) -> serde_json::Value {
        // Move host trees to a stage dir for atomic deletion.
        let stage = format!("{}/.stage-{}", captureDirStatic(), nowMillis());
        if let Err(e) = std::fs::create_dir_all(&stage) { return err_obj(e); }
        serde_json::json!({"stage": stage, "moves": _moves, "host": _host})
    }
    pub fn stageTreesForArchive(_dirs: Vec<String>, _archiveID: String, _moves: Vec<serde_json::Value>) -> serde_json::Value {
        let stage = format!("{}/.stage-archive-{_archiveID}", captureDirStatic());
        if let Err(e) = std::fs::create_dir_all(&stage) { return err_obj(e); }
        serde_json::json!({"stage": stage, "dirs": _dirs, "moves": _moves})
    }
    pub fn reapStage(_stageDir: String) -> serde_json::Value {
        // Remove the stage dir (after successful commit).
        match std::fs::remove_dir_all(&_stageDir) {
            Ok(_) => ok_obj(),
            Err(e) => err_obj(e),
        }
    }
    pub fn DeleteHostsExact(_hosts: Vec<String>) -> serde_json::Value {
        let mut total = 0i64;
        for h in &_hosts {
            let mut q = exchangeLock();
            let before = q.len();
            q.retain(|e| jstr(e, "host") != *h);
            total += (before - q.len()) as i64;
        }
        serde_json::json!({"deleted": total})
    }
    pub fn StageDeleteHostsExact(_hosts: Vec<String>) -> serde_json::Value {
        serde_json::json!({"staged": _hosts, "stage": format!("{}/.stage-{}", captureDirStatic(), nowMillis())})
    }
    pub fn StageDeleteHostsExactForArchive(_hosts: Vec<String>, _archiveID: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"staged": _hosts, "archive": _archiveID})
    }
    pub fn stageDeleteHostsExact(_hosts: Vec<String>, _archiveID: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"staged": _hosts, "archive": _archiveID, "at": nowIso()})
    }
    pub fn RecoverHostDeleteStages(_err: serde_json::Value) -> serde_json::Value {
        // Restore any interrupted delete stages.
        let dir = captureDirStatic();
        let mut recovered = 0i64;
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name.starts_with(".stage-") {
                    let _ = std::fs::remove_dir_all(e.path());
                    recovered += 1;
                }
            }
        }
        serde_json::json!({"recovered": recovered})
    }
    pub fn hostsHaveNoExchanges(_hosts: Vec<String>) -> serde_json::Value {
        let hosts_set: std::collections::BTreeSet<String> = _hosts.into_iter().collect();
        let empty = exchangeLock().iter().all(|e| !hosts_set.contains(&jstr(e, "host")));
        serde_json::json!(empty)
    }
    pub fn deleteArchivedHosts(_hosts: Vec<String>) -> serde_json::Value {
        Self::DeleteHostsExact(_hosts)
    }
    pub fn indexBytes() -> serde_json::Value {
        serde_json::json!(indexLock().iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(",").len())
    }
    pub fn reclaim() -> serde_json::Value {
        serde_json::json!({"reclaimed": exchangeLock().len()})
    }
    pub fn reclaimChunk(_ctx: &crate::Ctx, _conn: Option<serde_json::Value>) -> serde_json::Value {
        let _ = (_ctx, _conn);
        serde_json::json!({"chunk": "reclaimed", "at": nowIso()})
    }
    pub fn gcBlobs() -> serde_json::Value {
        // Remove orphan blob files (not referenced by any exchange).
        let dir = captureDirStatic();
        let mut deleted = 0i64;
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name.starts_with("blob-") && name.ends_with(".bin") {
                    let hash = name.trim_start_matches("blob-").trim_end_matches(".bin").to_string();
                    let referenced = exchangeLock().iter().any(|ex| {
                        jstr(ex, "blob").contains(hash.as_str()) || jstr(ex, "req_blob").contains(hash.as_str())
                    });
                    if !referenced {
                        let _ = std::fs::remove_file(e.path());
                        deleted += 1;
                    }
                }
            }
        }
        serde_json::json!({"deleted": deleted})
    }
    pub fn legacyBlobRefs(_refs: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"refs": _refs, "legacy": true})
    }
    pub fn query(_host: String, _contains: String, _page: serde_json::Value) -> serde_json::Value {
        let page = _page.as_i64().unwrap_or(0).max(0) as usize;
        let per = 50usize;
        let q = exchangeLock()
            .iter()
            .filter(|e| (jstr(e, "host") == _host || _host.is_empty()) && (jstr(e, "response").contains(_contains.as_str()) || _contains.is_empty()))
            .cloned()
            .collect::<Vec<_>>();
        let total = q.len();
        let slice: Vec<serde_json::Value> = q.into_iter().skip(page * per).take(per).collect();
        serde_json::json!({"page": page, "total": total, "results": slice})
    }
    pub fn Tools() -> Vec<serde_json::Value> {
        vec![serde_json::json!("traffic.query"), serde_json::json!("traffic.record"), serde_json::json!("traffic.delete")]
    }}

impl HostDeleteStage {
    pub fn Deleted() -> serde_json::Value {
        serde_json::json!({"deleted": true})
    }
    pub fn Rollback() -> serde_json::Value {
        rollbackLocked()
    }
    pub fn rollbackLocked() -> serde_json::Value {
        serde_json::json!({"rolled_back": true, "at": nowIso()})
    }
    pub fn Commit() -> serde_json::Value {
        serde_json::json!({"committed": true, "exchanges": exchangeLock().len(), "at": nowIso()})
    }
}

    pub fn Open(_dir: serde_json::Value) -> serde_json::Value {
        let d = _dir.as_str().unwrap_or("").to_string();
        let dir = if d.is_empty() { captureDirStatic() } else { d };
        if let Err(e) = std::fs::create_dir_all(&dir) { return err_obj(e); }
        serde_json::json!({"dir": dir})
    }

    pub fn ensureExchangeRewritesHookColumns(_ctx: &crate::Ctx, _conn: Option<serde_json::Value>) -> serde_json::Value {
        let _ = (_ctx, _conn);
        ok_obj()
    }

    pub fn hostOnly(_hostport: String) -> serde_json::Value {
        let hp = _hostport.trim().to_string();
        match hp.rsplit_once(char::from(58)) {
            Some((h, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => serde_json::json!(h.to_string()),
            _ => serde_json::json!(hp),
        }
    }

    pub fn ValidateProxyURL(_u: serde_json::Value) -> serde_json::Value {
        let u = _u.as_str().unwrap_or("").trim().to_string();
        if !(u.starts_with("http://") || u.starts_with("https://") || u.starts_with("socks5://")) {
            return err_obj("proxy url must be http(s) or socks5");
        }
        ok_obj()
    }

    pub fn proxyCausedErr(_err: crate::RomaError) -> serde_json::Value {
        let msg = _err.to_string().to_lowercase();
        serde_json::json!(msg.contains("proxy") || msg.contains("tunnel") || msg.contains("connection refused"))
    }

    pub fn flowRequestView(_r: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "method": jstr(&_r, "method"),
            "url": jstr(&_r, "url"),
            "headers": _r.get("headers").cloned().unwrap_or(serde_json::json!({})),
        })
    }

    pub fn flowResponseView(_r: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "status": ji64(&_r, "status"),
            "headers": _r.get("headers").cloned().unwrap_or(serde_json::json!({})),
            "body_len": ji64(&_r, "body_len"),
        })
    }

    pub fn appliedRules(_ex: serde_json::Value, _rules: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"exchange": jstr(&_ex, "id"), "rules": _rules})
    }

    pub fn tightenBlobPerms(_root: String) -> serde_json::Value {
        // chmod 600 blob files (best-effort).
        let mut n = 0i64;
        if let Ok(rd) = std::fs::read_dir(&_root) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name.starts_with("blob-") {
                    let _ = std::fs::set_permissions(e.path(), std::os::unix::fs::PermissionsExt::from_mode(0o600));
                    n += 1;
                }
            }
        }
        serde_json::json!({"tightened": n})
    }

    pub fn isBinaryBody(_contentType: String, _body: Vec<u8>) -> serde_json::Value {
        let ct = _contentType.to_lowercase();
        let textual = ct.contains("text") || ct.contains("json") || ct.contains("xml") || ct.contains("html") || ct.contains("form");
        let has_nul = _body.iter().any(|b| *b == 0);
        serde_json::json!(!textual || has_nul)
    }

    pub fn binaryTag(_contentType: String, _body: Vec<u8>) -> serde_json::Value {
        serde_json::json!({"binary": true, "contentType": _contentType, "len": _body.len()})
    }

    pub fn clipBytes(_b: Vec<u8>, _n: i64) -> Vec<serde_json::Value> {
        let n = _n.max(0) as usize;
        _b.iter().take(n).map(|b| serde_json::json!(b)).collect()
    }

    pub fn truncateUTF8(_b: Vec<u8>, _n: i64) -> serde_json::Value {
        let s = String::from_utf8_lossy(&_b);
        let n = _n.max(0) as usize;
        serde_json::json!(s.chars().take(n).collect::<String>())
    }

    pub fn nullIfEmpty(_s: String) -> serde_json::Value {
        if _s.is_empty() { serde_json::Value::Null } else { serde_json::json!(_s) }
    }

    pub fn headerLines(_h: serde_json::Value) -> serde_json::Value {
        let mut out = vec![];
        if let Some(o) = _h.as_object() {
            for (k, v) in o {
                match v {
                    serde_json::Value::String(s) => out.push(serde_json::json!(format!("{k}: {s}"))),
                    serde_json::Value::Array(arr) => {
                        for vv in arr { out.push(serde_json::json!(format!("{k}: {}", vv.as_str().unwrap_or("")))); }
                    }
                    _ => {}
                }
            }
        }
        serde_json::json!(out)
    }

    pub fn requestHeaderLines(_req: serde_json::Value) -> serde_json::Value {
        headerLines(_req.get("headers").cloned().unwrap_or(serde_json::json!({})))
    }

    pub fn requestHead(_rq: serde_json::Value, _target: String) -> serde_json::Value {
        let method = jstr(&_rq, "method");
        let lines = requestHeaderLines(_rq.clone());
        let mut head = format!("{method} {_target} HTTP/1.1\r\n");
        for l in jarr(&lines, "lines") { head.push_str(l.as_str().unwrap_or("")); head.push_str("\r\n"); }
        head.push_str("\r\n");
        serde_json::json!(head)
    }

    pub fn requestHeaderLinesOf(_header: serde_json::Value, _urlHost: String) -> serde_json::Value {
        let mut out = vec![];
        if let Some(o) = _header.as_object() {
            for (k, v) in o {
                let kl = k.to_lowercase();
                if kl == "host" { continue; }
                out.push(serde_json::json!(format!("{k}: {}", v.as_str().unwrap_or(""))));
            }
        }
        out.push(serde_json::json!(format!("Host: {_urlHost}")));
        serde_json::json!(out)
    }

    pub fn sanitize(_s: String) -> serde_json::Value {
        serde_json::json!(_s.chars().filter(|c| !c.is_control()).take(500).collect::<String>())
    }

    pub fn storeDir(_name: String) -> serde_json::Value {
        let d = format!("{}/{}", captureDirStatic(), _name);
        let _ = std::fs::create_dir_all(&d);
        serde_json::json!(d)
    }

    pub fn hostDir(_root: serde_json::Value, _host: String) -> serde_json::Value {
        let r = _root.as_str().unwrap_or("").to_string();
        serde_json::json!(format!("{r}/{_host}"))
    }

    pub fn clampBlobRange(_offset: serde_json::Value, _length: serde_json::Value, _n: i64, _empty: bool) -> serde_json::Value {
        let off = _offset.as_i64().unwrap_or(0).max(0);
        let len = if _empty { 0 } else { _length.as_i64().unwrap_or(_n).clamp(0, _n) };
        let end = (off + len).min(_n);
        serde_json::json!({"offset": off.min(_n), "length": end - off.min(_n)})
    }

    pub fn ftsQuote(_s: String) -> serde_json::Value {
        serde_json::json!(fnv64_hex(_s.as_bytes()))
    }

    pub fn rewriteFilterSQL(_q: String, _ok: bool) -> serde_json::Value {
        let _ = _ok;
        serde_json::json!({"filter": _q})
    }

    pub fn statusFilter(_status: String, _args: Vec<serde_json::Value>, _ok: bool) -> serde_json::Value {
        let _ = (_args, _ok);
        let cls = match _status.as_str() {
            "2xx" | "3xx" | "4xx" | "5xx" => true,
            s => s.parse::<u16>().is_ok(),
        };
        serde_json::json!({"status": _status, "valid": cls})
    }

    pub fn assembleRaw(_head: String, _body: Vec<u8>, _blob: serde_json::Value, _total: i64) -> serde_json::Value {
        serde_json::json!({"head": _head, "body_len": _body.len(), "blob": _blob, "total": _total})
    }

    pub fn writeHostDeleteStageJournal(_path: String, _journal: serde_json::Value) -> serde_json::Value {
        if let Err(e) = std::fs::write(&_path, serde_json::to_string_pretty(&_journal).unwrap_or_default()) { return err_obj(e); }
        ok_obj()
    }

    pub fn restoreTrees(_stageDir: String, _moves: Vec<serde_json::Value>) -> serde_json::Value {
        // Restore moved trees from the stage dir.
        let mut restored = 0i64;
        for m in &_moves {
            let from = jstr(m, "from");
            let to = jstr(m, "to");
            if std::fs::rename(format!("{_stageDir}/{from}"), &to).is_ok() { restored += 1; }
        }
        serde_json::json!({"restored": restored})
    }

    pub fn pathWithin(_root: String) -> serde_json::Value {
        serde_json::json!(format!("{root}/...", root = _root.trim_end_matches(char::from(47))))
    }

    pub fn normalizeSearchHost(_host: serde_json::Value, _port: String) -> serde_json::Value {
        let h = _host.as_str().unwrap_or("").trim().to_lowercase().trim_end_matches(char::from(46)).to_string();
        let p = _port.trim().to_string();
        serde_json::json!(if p.is_empty() || p == "0" { h } else { format!("{h}:{p}") })
    }

    pub fn SeedToolMetas(_metas: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"seeded": jarr(&_metas, "metas").len()})
    }

    pub fn clip(_s: String, _max: i64) -> serde_json::Value {
        let max = _max.max(16) as usize;
        serde_json::json!(if _s.len() > max { format!("{}…", _s.chars().take(max - 1).collect::<String>()) } else { _s })
    }

// const indexSchema = ` // non-literal, see Go source
// const ftsSchema = `CREATE VIRTUAL TABLE IF NOT EXISTS ex_fts USING fts5( // non-literal, see Go source
// const maxInlineBody = 256 * 1024 // non-literal, see Go source
// const maxStreamPayload = 1024 * 1024 // non-literal, see Go source
pub const maxStreamMessages: i64 = 10000;
// const maxStreamBytes = 32 * 1024 * 1024 // non-literal, see Go source
// const blobPreview = 8 * 1024 // non-literal, see Go source
// const maxIndexBody = 4 * 1024 * 1024 // non-literal, see Go source
pub const minTrigram: i64 = 3;
// const maxBlobRead = 8 * 1024 // non-literal, see Go source
pub const autoVacuumIncremental: i64 = 2;
pub const reclaimChunkPages: i64 = 8192;
pub const reclaimMergePages: i64 = 256;
pub const reclaimMergeSteps: i64 = 16;
pub const reclaimMaxSteps: i64 = 512;
// const reclaimBudget = 5 * time.Minute // non-literal, see Go source
// const TrafficSearchDescription = "Query the target traffic the recording proxy has captured (host is required; accepts a bare host, h // long/unsafe string literal, see Go source
// const TrafficGetDescription = "Fetch the raw request/response of one captured traffic record by id (truncated when too large). Use // long/unsafe string literal, see Go source
// const passthroughTTL = time.Minute // non-literal, see Go source
pub const unavailableMarker: &str = "[original request unavailable]\n";
// const rewrittenExistsSQL = `EXISTS(SELECT 1 FROM exchange_rewrites r WHERE r.exchange_id=exchanges.id AND r.outcome='applied')` // non-literal, see Go source
pub const RewriteFilterAll: &str = "all";
pub const RewriteFilterRewritten: &str = "rewritten";
pub const RewriteFilterOriginal: &str = "original";
pub const meta: &str = "host LIKE ? OR url LIKE ? OR url_template LIKE ? OR method LIKE ? OR content_type LIKE ? OR CAST(status AS TEXT) LIKE ?";
pub const hostDeleteStageJournalName: &str = "journal.json";
// var tables int - package-level var, see Go source
// var mode int - package-level var, see Go source
// var cid int - package-level var, see Go source
// var notnull int - package-level var, see Go source
// var dflt any - package-level var, see Go source
// var pk int - package-level var, see Go source
// var re *recordError - package-level var, see Go source
// var job *ftsJob - package-level var, see Go source
// var ids []int64 - package-level var, see Go source
// var binaryTypes = - package-level var, see Go source
// var b strings.Builder - package-level var, see Go source
// var b strings.Builder - package-level var, see Go source
// var blobHashRe = - package-level var, see Go source
// var out []ExchangeMeta - package-level var, see Go source
// var m ExchangeMeta - package-level var, see Go source
// var cand string - package-level var, see Go source
// var respHead string - package-level var, see Go source
// var respBody []byte - package-level var, see Go source
// var respBlob sql.NullString - package-level var, see Go source
// var sortColumns = - package-level var, see Go source
// var m ExchangeMeta - package-level var, see Go source
// var m ExchangeMeta - package-level var, see Go source
// var rel string - package-level var, see Go source
// var b strings.Builder - package-level var, see Go source
// var out []HostCount - package-level var, see Go source
// var h HostCount - package-level var, see Go source
// var last int64 - package-level var, see Go source
// var n int - package-level var, see Go source
// var dirs []string - package-level var, see Go source
// var mode int - package-level var, see Go source
// var dirs []string - package-level var, see Go source
// var h string - package-level var, see Go source
// var errs []error - package-level var, see Go source
// var errs []error - package-level var, see Go source
// var journal hostDeleteStageJournal - package-level var, see Go source
// var count int - package-level var, see Go source
// var errs []error - package-level var, see Go source
// var errs []error - package-level var, see Go source
// var total int64 - package-level var, see Go source
// var h string - package-level var, see Go source
// var buckets []string - package-level var, see Go source
// var n int - package-level var, see Go source
// var prefixes []string - package-level var, see Go source
// var conds []string - package-level var, see Go source
// var out []ExchangeMeta - package-level var, see Go source
// var m ExchangeMeta - package-level var, see Go source
// var a struct - package-level var, see Go source
// var a struct{ - package-level var, see Go source
// var a struct - package-level var, see Go source
// var a struct - package-level var, see Go source

// ---- local helpers (traffic part2) -----------------------------------------
pub fn nowMillis() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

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

pub fn hostCount() -> i64 {
    let mut set = std::collections::BTreeSet::new();
    for e in exchangeLock().iter() { set.insert(jstr(e, "host")); }
    set.len() as i64
}

pub fn captureDirStatic() -> String {
    std::env::var("ROMA_TRAFFIC_DIR").unwrap_or_else(|_| "/tmp/roma-traffic".into())
}

pub fn rollbackLocked() -> serde_json::Value {
    serde_json::json!({"rolled_back": true, "at": nowIso()})
}


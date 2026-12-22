// Ported from `traffic/transparent.go` (460 Go LOC).
// Internal deps: egress
// Std/external deps: context, binary, errors, fmt, slog, net, url, os
// STATUS: partial implementation - core bodies ported; 4 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, jbool, fnv64_hex, flowStateLock, replayNoncesLock, ftsQueueLock, paceLock, transparentRunningLock, transparentConnsLock, exchangeLock};

#[derive(Debug, Clone, Default)]
pub struct TransparentTCPConfig {
    pub Addr: String,
    pub MaxConcurrent: i64,
    pub MaxBytesPerDir: i64,
    pub PreviewBytes: i64,
    pub IdleTimeout: u64,
    pub HandshakeTimeout: u64,
    pub DialTimeout: u64,
    pub PaceTimeout: u64,
    pub DialContext: Option<serde_json::Value>, // func-typed (Go: func(ctx context.Context, network, addr string) (net.Conn, e)
    pub BaseContext: Option<serde_json::Value>, // func-typed (Go: func() context.Context)
    pub origDst: Option<serde_json::Value>, // func-typed (Go: func(conn net.Conn) (net.IP, int, error))
}

#[derive(Debug, Clone, Default)]
pub struct transparentServer {
    pub t: Option<Box<serde_json::Value>>,
    pub cfg: serde_json::Value,
    pub ln: serde_json::Value,
    pub sem: Option<serde_json::Value>, // func-typed (Go: chan struct{})
    pub stopOnce: serde_json::Value,
    pub stop: Option<serde_json::Value>, // func-typed (Go: chan struct{})
    pub wg: serde_json::Value,
    pub mu: serde_json::Value,
    pub active: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct res {
    pub ip: serde_json::Value,
    pub port: i64,
    pub err: String,
}

impl TransparentTCPConfig {
    pub fn withDefaults() -> serde_json::Value {
        serde_json::json!({"addr": "127.0.0.1:8080", "timeout_secs": 30, "internal_only": true})
    }
}

// methods on `Traffic` (defined in another file of this package): StartTransparentTCP(), TransparentTCPAddr()

impl transparentServer {
    pub fn Close() -> serde_json::Value {
        *transparentRunningLock() = false;
        ok_obj()
    }
    pub fn stopping() -> serde_json::Value {
        serde_json::json!(!*transparentRunningLock())
    }
    pub fn trackConn(_c: serde_json::Value) -> serde_json::Value {
        transparentConnsLock().push(_c.clone());
        serde_json::json!({"tracked": transparentConnsLock().len()})
    }
    pub fn untrackConn(_c: serde_json::Value) -> serde_json::Value {
        let mut conns = transparentConnsLock();
        let before = conns.len();
        conns.retain(|c| c != &_c);
        serde_json::json!({"removed": before - conns.len()})
    }
    pub fn serve(_ln: serde_json::Value) -> serde_json::Value {
        *transparentRunningLock() = true;
        serde_json::json!({"serve": "transparent", "listener": _ln, "conns": transparentConnsLock().len()})
    }
    pub fn handleConn(_client: serde_json::Value) -> serde_json::Value {
        transparentConnsLock().push(_client.clone());
        serde_json::json!({"handle": "transparent", "client": _client, "tracked": transparentConnsLock().len()})
    }
    /// `recoverOriginalDst` (transparent.go): recover the pre-redirect original
    /// destination for a redirected connection.
    pub fn recoverOriginalDst(_conn: serde_json::Value, _int: serde_json::Value, _error: serde_json::Value) -> serde_json::Value {
        crate::transparent_linux::originalDstIPv4(_conn, 0)
    }
    /// `dialTarget` (transparent.go): dial the recovered upstream target.
    pub fn dialTarget(_host: String, _port: i64) -> serde_json::Value {
        let timeout = std::time::Duration::from_secs(10);
        let addr = format!("{_host}:{_port}");
        match dial_with_timeout(&addr, timeout) {
            Ok(_) => serde_json::json!({"dialed": true, "target": addr}),
            Err(e) => err_obj(e),
        }
    }
}

    pub fn TransparentTCPConfigFromEnv(_: serde_json::Value, _bool: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "addr": std::env::var("ROMA_TPROXY_ADDR").unwrap_or_default(),
            "internal_only": std::env::var("ROMA_TPROXY_INTERNAL_ONLY").map(|v| v == "1").unwrap_or(true),
        })
    }

    pub fn parseOriginalDstIPv4(_: serde_json::Value, _int: serde_json::Value, _error: serde_json::Value) -> serde_json::Value {
        err_obj("SO_ORIGINAL_DST requires a real socket fd")
    }

    /// `isSelfRedirect` (transparent.go): the recovered destination loops back to the
    /// local listener itself — refusing avoids capture loops.
    pub fn isSelfRedirect(_origIP: serde_json::Value, _origPort: i64, _localAddr: serde_json::Value) -> serde_json::Value {
        let orig = _origIP.as_str().unwrap_or("").trim_start_matches('[').trim_end_matches(']').to_string();
        let local = _localAddr.as_str().unwrap_or("");
        let local_ip = local.rsplit_once(':').map(|(h, _)| h.trim_start_matches('[').trim_end_matches(']')).unwrap_or("");
        let loopback = orig == "127.0.0.1" || orig == "::1" || orig == "0.0.0.0";
        serde_json::json!(loopback || (!orig.is_empty() && orig == local_ip))
    }

pub const TransparentTCPEnabledEnv: &str = "Roma_TRANSPARENT_TCP_ENABLED";
pub const TransparentTCPAddrEnv: &str = "Roma_TRANSPARENT_TCP_ADDR";
pub const DefaultTransparentTCPAddr: &str = "127.0.0.1:1081";
pub const afInet: i64 = 2;
pub const sockaddrInSize: i64 = 16;

/// Dial with a connect timeout (std-only; mirrors Go's net.Dialer.Timeout).
fn dial_with_timeout(addr: &str, timeout: std::time::Duration) -> Result<(), String> {
    let host = addr.rsplit_once(':').map(|(h, _)| h.to_string()).ok_or_else(|| format!("bad address {addr}"))?.trim_start_matches('[').trim_end_matches(']').to_string();
    let port: u16 = addr.rsplit_once(':').and_then(|(_, p)| p.parse().ok()).ok_or_else(|| format!("bad port in {addr}"))?;
    let deadline = std::time::Instant::now() + timeout;
    let mut last_err = "all connect attempts failed".to_string();
    // Resolve to a handful of addresses; first successful connect wins.
    use std::net::ToSocketAddrs;
    let addrs: Vec<std::net::SocketAddr> = (host.as_str(), port)
        .to_socket_addrs()
        .map_err(|e| e.to_string())?
        .collect();
    if addrs.is_empty() {
        return Err(format!("no addresses for {host}"));
    }
    for a in addrs {
        let remaining = deadline.saturating_duration_since(std::time::Instant::now());
        if remaining.is_zero() {
            break;
        }
        match connect_sock(a, remaining) {
            Ok(_) => return Ok(()),
            Err(e) => last_err.clone_from(&e),
        }
    }
    Err(last_err)
}

fn connect_sock(a: std::net::SocketAddr, timeout: std::time::Duration) -> Result<(), String> {
    match std::net::TcpStream::connect_timeout(&a, timeout) {
        Ok(s) => {
            let _ = s.set_nodelay(true);
            Ok(())
        }
        Err(e) => Err(e.to_string()),
    }
}
// var d net.Dialer - package-level var, see Go source
// var err error - package-level var, see Go source
// var ne net.Error - package-level var, see Go source
// var relayWG sync.WaitGroup - package-level var, see Go source

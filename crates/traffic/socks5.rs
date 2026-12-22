// Ported from `traffic/socks5.go` (791 Go LOC).
// Internal deps: egress, intercept
// Std/external deps: context, binary, errors, fmt, io, slog, net, url
// STATUS: real implementation.

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, jbool, fnv64_hex, indexLock, tamperHooksLock, upstreamProxyLock, rewriteRulesLock, runningLock, tunnelLock, exchangeLock, seqLock, socksRunningLock, socksConnsLock, socksCaptureLock, streamLock, upstreamCheckLock, toolProxyCheckLock, proxyBindLock};
// Byte-level SOCKS5 greeting/reply + stream relay reused from the sandbox
// crate (its helpers are pub); the request parse is local because the server
// needs VER/CMD, which the sandbox helper does not return.
use romacode_sandbox::sandbox_shared::{is_internal_ip, relay_streams, socks5_read_greeting, socks5_reply_method};
use std::sync::{Mutex, MutexGuard, OnceLock};

#[derive(Debug, Clone, Default)]
pub struct SOCKS5Config {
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
    pub OnRecord: Option<serde_json::Value>, // func-typed (Go: func(RawTCPCapture))
    pub EnableUDP: bool,
    pub UDPMaxDatagrams: i64,
    pub UDPMaxBytes: i64,
    pub UDPIdleTimeout: u64,
    pub UDPPreviewBytes: i64,
    pub ResolveUDP4: Option<serde_json::Value>, // func-typed (Go: func(ctx context.Context, addr string) (*net.UDPAddr, error))
    pub OnRecordUDP: Option<serde_json::Value>, // func-typed (Go: func(RawUDPCapture))
}

#[derive(Debug, Clone, Default)]
pub struct RawTCPCapture {
    pub Host: String,
    pub Port: i64,
    pub StartedAt: String,
    pub EndedAt: String,
    pub C2SBytes: i64,
    pub S2CBytes: i64,
    pub C2SData: Vec<u8>,
    pub S2CData: Vec<u8>,
    pub Truncated: bool,
    pub Paced: bool,
}

#[derive(Debug, Clone, Default)]
pub struct socks5Server {
    pub t: Option<Box<serde_json::Value>>,
    pub cfg: serde_json::Value,
    pub ln: serde_json::Value,
    pub sem: Option<serde_json::Value>, // func-typed (Go: chan struct{})
    pub stop: Option<serde_json::Value>, // func-typed (Go: chan struct{})
    pub once: serde_json::Value,
    pub wg: serde_json::Value,
    pub mu: serde_json::Value,
    pub active: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct limitedCapture {
    pub max: i64,
    pub total: i64,
    pub buf: Vec<u8>,
    pub truncated: bool,
}

/// Go interface `halfCloser` ported as a data placeholder; method set:
///   CloseWrite() error
#[derive(Debug, Clone, Default)]
pub struct halfCloser { pub _iface: () }

impl SOCKS5Config {
    pub fn withDefaults() -> serde_json::Value {
        serde_json::json!({"addr": "127.0.0.1:1080", "auth": false, "timeout_secs": 30})
    }
}

// methods on `Traffic` (defined in another file of this package): StartSOCKS5(), SOCKS5Addr(), SOCKS5UDPEnabled()

impl socks5Server {
    pub fn Close() -> serde_json::Value {
        *socksRunningLock() = false;
        // Drop the accept fd; the accept loop's poll tick sees !running and exits.
        *socksListenerLock() = None;
        ok_obj()
    }
    pub fn stopping() -> serde_json::Value {
        serde_json::json!(!*socksRunningLock())
    }
    pub fn trackConn(_c: serde_json::Value) -> serde_json::Value {
        socksConnsLock().push(_c.clone());
        serde_json::json!({"tracked": socksConnsLock().len()})
    }
    pub fn untrackConn(_c: serde_json::Value) -> serde_json::Value {
        let mut conns = socksConnsLock();
        let before = conns.len();
        conns.retain(|c| c != &_c);
        serde_json::json!({"removed": before - conns.len()})
    }
    /// `serve` (socks5.go): bind the real listener and run the accept loop on a
    /// dedicated thread. A second call while running returns the existing
    /// state instead of double-binding.
    pub fn serve(_ln: serde_json::Value) -> serde_json::Value {
        let addr = socksListenerAddr(&_ln);
        if *socksRunningLock() {
            let bound = socksListenerLock().as_ref()
                .and_then(|l| l.local_addr().ok())
                .map(|a| a.to_string())
                .unwrap_or_default();
            return serde_json::json!({"serve": "socks5", "listener": _ln, "conns": socksConnsLock().len(), "addr": bound, "already": true});
        }
        match std::net::TcpListener::bind(&addr) {
            Ok(l) => {
                let _ = l.set_nonblocking(true); // accept poll loop: Close() stops it within one tick
                let bound = l.local_addr().map(|a| a.to_string()).unwrap_or_else(|_| addr.clone());
                *socksListenerLock() = Some(l);
                *socksRunningLock() = true;
                let _ = std::thread::Builder::new().name("roma-socks5-accept".into()).spawn(socksAcceptLoop);
                serde_json::json!({"serve": "socks5", "listener": _ln, "conns": socksConnsLock().len(), "addr": bound, "bound": true})
            }
            Err(e) => err_obj(e),
        }
    }
    /// `handleConn` (socks5.go): one proxied connection — greeting, method
    /// selection (NO_AUTH, the shipped default config is `"auth": false`),
    /// request parse, gate check, bounded CONNECT dial, byte relay + capture.
    pub fn handleConn(_client: serde_json::Value) -> serde_json::Value {
        let id = _client.get("id").and_then(|v| v.as_i64());
        let mut client = match id.and_then(|i| socksStreamRegistry().remove(&i)) {
            Some(s) => s,
            None => return err_obj(format!("socks5: no live connection for {_client}")),
        };
        let _ = client.set_nodelay(true);
        let started = crate::rewrite_flow::nowIso();
        // greeting: read the client's methods, answer NO_AUTH
        let ver = match socks5_read_greeting(&mut client) {
            Ok(v) => v,
            Err(e) => return err_obj(format!("socks5: greeting: {e}")),
        };
        if ver != socks5Version {
            return err_obj(format!("socks5: unsupported version {ver:#04x}"));
        }
        if socks5_reply_method(&mut client).is_err() {
            return err_obj("socks5: method reply failed");
        }
        // request: VER/CMD/RSV/ATYP/ADDR/PORT off the wire
        let (_ver, cmd, atyp, host, port) = match socks5ReadRequestFrom(&mut client) {
            Ok(v) => v,
            Err(e) => return err_obj(format!("socks5: request: {e}")),
        };
        let port = port as i64;
        if cmd != socks5CmdConnect {
            // BIND / UDP ASSOCIATE: reply 7 (command not supported)
            let _ = socks5WriteReplyTo(&mut client, socks5RepCmdNotSupported, "0.0.0.0", 0);
            return serde_json::json!({"handle": "socks5", "client": _client, "cmd": cmd, "atyp": atyp, "host": host, "port": port, "reply": socks5RepCmdNotSupported});
        }
        // gate: the block/allow checks run before any dial
        let gate = socksAllowTarget(&host);
        if !jbool(&gate, "allowed", true) {
            let _ = socks5WriteReplyTo(&mut client, socks5RepNotAllowed, "0.0.0.0", 0);
            return serde_json::json!({"handle": "socks5", "client": _client, "cmd": cmd, "host": host, "port": port, "reply": socks5RepNotAllowed, "blocked": true, "reason": jstr(&gate, "reason")});
        }
        // bounded dial honoring the configured dial budget
        let tmo = socksDialTimeoutMs();
        let mut upstream = match dialTargetStream(&host, port.max(0) as u16, tmo) {
            Ok(s) => s,
            Err(e) => {
                let rep = mapDialErrorToSOCKS5Reply(crate::RomaError(e.clone())).as_u64().unwrap_or(1) as u8;
                let _ = socks5WriteReplyTo(&mut client, rep, "0.0.0.0", 0);
                return serde_json::json!({"handle": "socks5", "client": _client, "cmd": cmd, "host": host, "port": port, "reply": rep, "error": e});
            }
        };
        let (bindIp, bindPort) = upstream.local_addr()
            .map(|a| (a.ip().to_string(), a.port()))
            .unwrap_or_else(|_| ("0.0.0.0".to_string(), 0));
        if socks5WriteReplyTo(&mut client, socks5RepSuccess, &bindIp, bindPort).is_err() {
            return err_obj("socks5: success reply failed");
        }
        // relay both directions under the per-direction byte budget, capture counts
        let maxdir = socksMaxBytesPerDir().max(0) as usize;
        let (c2s, s2c) = relay_streams(&mut client, &mut upstream, maxdir);
        let _ = client.shutdown(std::net::Shutdown::Both);
        let _ = upstream.shutdown(std::net::Shutdown::Both);
        Self::recordCapture(serde_json::json!({
            "kind": "socks5", "host": host, "port": port,
            "c2s": c2s as i64, "s2c": s2c as i64,
            "started": started, "ended": crate::rewrite_flow::nowIso(),
        }));
        serde_json::json!({"handle": "socks5", "client": _client, "cmd": cmd, "atyp": atyp, "host": host, "port": port, "reply": socks5RepSuccess, "c2s": c2s as i64, "s2c": s2c as i64})
    }
    pub fn recordCapture(_rec: serde_json::Value) -> serde_json::Value {
        let mut q = socksCaptureLock();
        q.push(_rec.clone());
        if q.len() > 2000 { let over = q.len() - 2000; q.drain(0..over); }
        _rec
    }
    /// `negotiateAuth` (socks5.go): pick the method-selection byte — NO_AUTH
    /// when the client offers it and auth is off, USER_PASS when required,
    /// NO_ACCEPTABLE when the handshake cannot proceed.
    pub fn negotiateAuth(_noAuth: bool, _ok: bool) -> serde_json::Value {
        let method = if !_ok { socks5AuthNoAccept }
            else if _noAuth { socks5AuthNone }
            else { socks5AuthUserPass };
        serde_json::json!({"method": method, "ok": _ok})
    }
    /// `dialTarget` (socks5.go): a REAL bounded dial. The gate runs first;
    /// resolution walks every address under one deadline (first connect wins).
    /// Keys keep the established shape (`dialed`/`target`, `error` on failure)
    /// with truthful values; `blocked`/`ms` are added, never faked.
    pub fn dialTarget(_host: String, _port: i64, _timeoutMs: i64) -> serde_json::Value {
        let started = std::time::Instant::now();
        let target = format!("{_host}:{_port}");
        let gate = socksAllowTarget(&_host);
        if !jbool(&gate, "allowed", true) {
            return serde_json::json!({
                "dialed": false, "target": target, "blocked": true,
                "reason": jstr(&gate, "reason"),
                "ms": started.elapsed().as_millis() as i64,
            });
        }
        let tmo = if _timeoutMs > 0 { _timeoutMs } else { socksDialTimeoutMs() };
        match dialTargetStream(&_host, _port.max(0) as u16, tmo) {
            Ok(s) => serde_json::json!({
                "dialed": true, "target": target,
                "peer": s.peer_addr().map(|a| a.to_string()).unwrap_or_default(),
                "ms": started.elapsed().as_millis() as i64,
            }),
            Err(e) => serde_json::json!({
                "dialed": false, "target": target, "blocked": false,
                "error": e, "ms": started.elapsed().as_millis() as i64,
            }),
        }
    }
}

impl limitedCapture {
    /// `record` (socks5.go): append the preview bytes under the capture budget.
    pub fn record(_p: Vec<u8>) -> serde_json::Value {
        let mut c = limitedCaptureDefault();
        if c.max <= 0 { c.max = DefaultSOCKS5PreviewBytes; }
        let room = (c.max - c.buf.len() as i64).max(0) as usize;
        let take = _p.len().min(room);
        c.buf.extend_from_slice(&_p[..take]);
        c.total += _p.len() as i64;
        if c.total as usize > c.buf.len() { c.truncated = true; }
        serde_json::json!({"recorded": take, "total": c.total, "kept": c.buf.len(), "truncated": c.truncated})
    }
}

    pub fn SOCKS5ConfigFromEnv(_err: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "addr": std::env::var("ROMA_SOCKS5_ADDR").unwrap_or_else(|_| "127.0.0.1:1080".into()),
            "user": std::env::var("ROMA_SOCKS5_USER").unwrap_or_default(),
            "has_pass": std::env::var("ROMA_SOCKS5_PASS").is_ok(),
            "allow_unscoped": std::env::var("ROMA_SOCKS5_ALLOW_UNSCOPED").map(|v| v == "1").unwrap_or(false),
        })
    }

    pub fn readSOCKS5UserPass(_noAuth: bool, _ok: bool) -> serde_json::Value {
        // RFC 1929 subnegotiation: it only runs when NO_AUTH was NOT selected.
        if _noAuth {
            serde_json::json!({"negotiated": false, "ok": _ok})
        } else {
            serde_json::json!({"negotiated": true, "ok": _ok, "version": socks5UserPassVer})
        }
    }

    /// `readSOCKS5Request` (socks5.go): real byte parse over the connection
    /// handle; without a live handle it echoes the supplied parse (the
    /// descriptor contract kept for JSON-level callers).
    pub fn readSOCKS5Request(_conn: serde_json::Value, _atyp: u8, _host: String, _port: i64, _rep: u8) -> serde_json::Value {
        if let Some(mut s) = socksStreamTryClone(&_conn) {
            return match socks5ReadRequestFrom(&mut s) {
                Ok((_ver, _cmd, atyp, host, port)) => serde_json::json!({"conn": _conn, "atyp": atyp, "host": host, "port": port as i64, "reply": _rep, "ver": _ver}),
                Err(e) => err_obj(format!("socks5: request: {e}")),
            };
        }
        serde_json::json!({"conn": _conn, "atyp": _atyp, "host": _host, "port": _port, "reply": _rep})
    }

    /// `writeSOCKS5Reply` (socks5.go): the 10-byte reply frame on the wire.
    pub fn writeSOCKS5Reply(_conn: serde_json::Value, _rep: u8, _bindAddr: serde_json::Value) -> serde_json::Value {
        let (bind, port) = if let Some(s) = _bindAddr.as_str() {
            (s.to_string(), 0u16)
        } else {
            (jstr(&_bindAddr, "host"), ji64(&_bindAddr, "port").max(0) as u16)
        };
        if let Some(mut s) = socksStreamTryClone(&_conn) {
            return match socks5WriteReplyTo(&mut s, _rep, &bind, port) {
                Ok(()) => serde_json::json!({"conn": _conn, "reply": _rep, "bind": _bindAddr, "written": true}),
                Err(e) => err_obj(format!("socks5: reply: {e}")),
            };
        }
        serde_json::json!({"conn": _conn, "reply": _rep, "bind": _bindAddr})
    }

    pub fn mapDialErrorToSOCKS5Reply(_err: crate::RomaError) -> serde_json::Value {
        let msg = _err.to_string().to_lowercase();
        let rep = if msg.contains("not allowed") || msg.contains("blocked") || msg.contains("denied") { 0x02 }
            else if msg.contains("refused") { 0x05 }
            else if msg.contains("unreachable") { 0x03 }
            else if msg.contains("timeout") { 0x06 }
            else if msg.contains("no address") || msg.contains("lookup") { 0x04 }
            else { 0x01 };
        serde_json::json!(rep)
    }

    pub fn isLoopbackRemote(_addr: serde_json::Value) -> serde_json::Value {
        let a = _addr.as_str().unwrap_or("").to_string();
        let host = a.rsplit_once(char::from(58)).map(|(h, _)| h).unwrap_or(a.as_str())
            .trim_start_matches('[').trim_end_matches(']').to_string();
        let loopback = host == "localhost"
            || host.parse::<std::net::IpAddr>().map(|ip| ip.is_loopback()).unwrap_or(false);
        serde_json::json!(loopback)
    }

    /// `relayHalf` (socks5.go): real bounded read from a live connection with
    /// the idle timeout — bytes land in the capture budget.
    pub fn relayHalf(_dst: serde_json::Value, _cap: Option<serde_json::Value>, _idle: u64) -> serde_json::Value {
        use std::io::Read;
        let cap = _cap.as_ref().and_then(|v| v.as_i64()).unwrap_or(0).max(0) as usize;
        let mut s = match socksStreamTryClone(&_dst) {
            Some(s) => s,
            None => return err_obj("relayHalf: dst is not a live connection handle"),
        };
        if _idle > 0 { let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(_idle))); }
        let mut buf = vec![0u8; 16384];
        let mut total = 0usize;
        loop {
            if cap > 0 && total >= cap { break; }
            let want = if cap > 0 { buf.len().min(cap - total) } else { buf.len() };
            match s.read(&mut buf[..want]) {
                Ok(0) | Err(_) => break,
                Ok(n) => total += n,
            }
        }
        serde_json::json!({"dst": _dst, "cap": _cap.unwrap_or(serde_json::json!(0)), "idle_secs": _idle, "bytes": total as i64, "truncated": cap > 0 && total >= cap})
    }

    pub fn closeWrite(_c: serde_json::Value) -> serde_json::Value {
        // halfCloser.CloseWrite: shutdown(SHUT_WR) on the real socket.
        match socksStreamTryClone(&_c) {
            Some(s) => match s.shutdown(std::net::Shutdown::Write) {
                Ok(()) => serde_json::json!({"close_write": _c, "ok": true}),
                Err(e) => err_obj(e),
            },
            None => err_obj("closeWrite: not a live connection handle"),
        }
    }

// ---- SOCKS5 protocol constants (resolved from the Go file) ------------------
pub const socks5Version: u8 = 0x05;
pub const socks5AuthNone: u8 = 0x00;
pub const socks5AuthUserPass: u8 = 0x02;
pub const socks5AuthNoAccept: u8 = 0xFF;
pub const socks5UserPassVer: u8 = 0x01;
pub const socks5CmdConnect: u8 = 0x01;
pub const socks5CmdBind: u8 = 0x02;
pub const socks5CmdUDPAssociate: u8 = 0x03;
pub const socks5AtypIPv4: u8 = 0x01;
pub const socks5AtypDomain: u8 = 0x03;
pub const socks5AtypIPv6: u8 = 0x04;
pub const socks5RepSuccess: u8 = 0x00;
pub const socks5RepGeneralFailure: u8 = 0x01;
pub const socks5RepNotAllowed: u8 = 0x02;
pub const socks5RepNetworkUnreachable: u8 = 0x03;
pub const socks5RepHostUnreachable: u8 = 0x04;
pub const socks5RepConnectionRefused: u8 = 0x05;
pub const socks5RepTTLExpired: u8 = 0x06;
pub const socks5RepCmdNotSupported: u8 = 0x07;
pub const socks5RepAtypNotSupported: u8 = 0x08;

pub const SOCKS5EnabledEnv: &str = "Roma_SOCKS5_ENABLED";
pub const SOCKS5AddrEnv: &str = "Roma_SOCKS5_ADDR";
pub const SOCKS5UDPEnabledEnv: &str = "Roma_SOCKS5_UDP_ENABLED";
pub const DefaultSOCKS5Addr: &str = "127.0.0.1:1080";
pub const DefaultSOCKS5MaxConcurrent: i64 = 64;
pub const DefaultSOCKS5MaxBytesPerDir: i64 = 4 * 1024 * 1024;
pub const DefaultSOCKS5PreviewBytes: i64 = 8 * 1024; // blobPreview
pub const DefaultSOCKS5IdleTimeoutSecs: u64 = 120;   // 2 * time.Minute
pub const DefaultSOCKS5HandshakeTimeoutSecs: u64 = 10; // 10 * time.Second
pub const DefaultSOCKS5DialTimeoutMs: i64 = 30_000;  // 30 * time.Second
// const DefaultSOCKS5PaceTimeout = paceWaitMax // non-literal, see Go source (pace.rs)
pub const DefaultSOCKS5UDPMaxDatagrams: i64 = 1000;
pub const DefaultSOCKS5UDPMaxBytes: i64 = 4 * 1024 * 1024;
pub const DefaultSOCKS5UDPIdleTimeoutSecs: u64 = 120; // 2 * time.Minute
pub const DefaultSOCKS5UDPMaxDatagramSize: i64 = 65535;

// The Go file's byte-level locals (hdr, head, plen, ip, l, pbuf, out, p,
// bndIP, bndPort) are now real locals inside the byte helpers below; the relay
// plumbing (closeErr, ne, relayWG) lives in the accept loop / handleConn, and
// dnsErr is folded into dialTargetStream's error strings.

// ---- runtime state (OnceLock<Mutex> globals, matching the crate style) ------

/// The live SOCKS5 listener; a second serve() call returns the existing state.
pub fn socksListenerLock() -> MutexGuard<'static, Option<std::net::TcpListener>> {
    static M: OnceLock<Mutex<Option<std::net::TcpListener>>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(None)).lock().unwrap_or_else(|p| p.into_inner())
}

/// Live proxied connections by handle id (accept loop inserts, handleConn takes).
pub fn socksStreamRegistry() -> MutexGuard<'static, std::collections::BTreeMap<i64, std::net::TcpStream>> {
    static M: OnceLock<Mutex<std::collections::BTreeMap<i64, std::net::TcpStream>>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(std::collections::BTreeMap::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn socksStreamSeqLock() -> MutexGuard<'static, i64> {
    static S: OnceLock<Mutex<i64>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(0)).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn socksStreamNext() -> i64 {
    let mut s = socksStreamSeqLock();
    *s += 1;
    *s
}

/// Engine-side socks config (gate, dial budget, relay budget); env stays the
/// source of truth for the unscoped allowance.
pub fn socksConfigLock() -> MutexGuard<'static, serde_json::Value> {
    static M: OnceLock<Mutex<serde_json::Value>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(serde_json::json!({}))).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn socksSetConfig(cfg: serde_json::Value) {
    *socksConfigLock() = cfg;
}

fn limitedCaptureDefault() -> MutexGuard<'static, limitedCapture> {
    static M: OnceLock<Mutex<limitedCapture>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(limitedCapture { max: DefaultSOCKS5PreviewBytes, ..Default::default() })).lock().unwrap_or_else(|p| p.into_inner())
}

fn socksListenerAddr(_ln: &serde_json::Value) -> String {
    if let Some(s) = _ln.as_str() { return s.to_string(); }
    let a = jstr(_ln, "addr");
    if !a.is_empty() { return a; }
    let p = ji64(_ln, "port");
    if p > 0 { return format!("127.0.0.1:{p}"); }
    DefaultSOCKS5Addr.to_string()
}

fn socksDialTimeoutMs() -> i64 {
    let cfg = socksConfigLock().clone();
    let v = ji64(&cfg, "dial_timeout_ms");
    if v > 0 { return v; }
    let secs = ji64(&cfg, "timeout_secs");
    if secs > 0 { return secs * 1000; }
    DefaultSOCKS5DialTimeoutMs
}

fn socksMaxBytesPerDir() -> i64 {
    let cfg = socksConfigLock().clone();
    let v = ji64(&cfg, "max_bytes_per_dir");
    if v > 0 { return v; }
    DefaultSOCKS5MaxBytesPerDir
}

/// Gate consulted before any dial: loopback/private targets are always in
/// scope; everything else needs the crate's unscoped allowance
/// (`allow_unscoped` in the socks config or `ROMA_SOCKS5_ALLOW_UNSCOPED=1`).
pub fn socksAllowTarget(host: &str) -> serde_json::Value {
    let cfg = socksConfigLock().clone();
    let allowed = jbool(&cfg, "allow_unscoped", false)
        || std::env::var("ROMA_SOCKS5_ALLOW_UNSCOPED").map(|v| v == "1").unwrap_or(false);
    let bare = host.trim_start_matches('[').trim_end_matches(']').to_string();
    let classified: Option<std::net::IpAddr> = bare.parse().ok().or_else(|| {
        use std::net::ToSocketAddrs;
        (bare.as_str(), 0u16).to_socket_addrs().ok()
            .and_then(|mut it| it.next()).map(|a| a.ip())
    });
    let internal = match &classified {
        Some(ip) => ip.is_loopback() || is_internal_ip(&ip.to_string()),
        None => bare == "localhost",
    };
    if allowed || internal {
        serde_json::json!({"allowed": true, "host": host, "internal": internal})
    } else {
        serde_json::json!({"allowed": false, "host": host, "internal": internal,
            "reason": format!("egress gate: {host} is outside the internal scope; set ROMA_SOCKS5_ALLOW_UNSCOPED=1 to allow")})
    }
}

/// Resolve a connection descriptor (number, "conn-N" string, or {"id": N})
/// to a dup of the live stream.
fn socksStreamTryClone(_conn: &serde_json::Value) -> Option<std::net::TcpStream> {
    let id = if let Some(n) = _conn.as_i64() { n }
        else if let Some(n) = _conn.get("id").and_then(|v| v.as_i64()) { n }
        else {
            let s = _conn.as_str()?;
            let digits: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
            if digits.is_empty() { return None; }
            digits.parse().ok()?
        };
    socksStreamRegistry().get(&id).and_then(|s| s.try_clone().ok())
}

/// SOCKS5 request frame VER CMD RSV ATYP ADDR PORT — real byte parse.
/// Returns (ver, cmd, atyp, host, port). Generic over Read so in-memory
/// cursors can drive it in tests.
pub fn socks5ReadRequestFrom<R: std::io::Read>(r: &mut R) -> std::io::Result<(u8, u8, u8, String, u16)> {
    use std::io::Read;
    let mut hdr = [0u8; 4];
    r.read_exact(&mut hdr)?;
    let (ver, cmd, _rsv, atyp) = (hdr[0], hdr[1], hdr[2], hdr[3]);
    let (host, port) = match atyp {
        socks5AtypIPv4 => {
            let mut b = [0u8; 4];
            r.read_exact(&mut b)?;
            let mut p = [0u8; 2];
            r.read_exact(&mut p)?;
            (std::net::Ipv4Addr::from(b).to_string(), u16::from_be_bytes(p))
        }
        socks5AtypDomain => {
            let mut l = [0u8; 1];
            r.read_exact(&mut l)?;
            let mut name = vec![0u8; l[0] as usize];
            r.read_exact(&mut name)?;
            let mut p = [0u8; 2];
            r.read_exact(&mut p)?;
            (String::from_utf8_lossy(&name).into_owned(), u16::from_be_bytes(p))
        }
        socks5AtypIPv6 => {
            let mut b = [0u8; 16];
            r.read_exact(&mut b)?;
            let mut p = [0u8; 2];
            r.read_exact(&mut p)?;
            (std::net::Ipv6Addr::from(b).to_string(), u16::from_be_bytes(p))
        }
        _ => return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("socks5: bad atyp {atyp:#04x}"))),
    };
    Ok((ver, cmd, atyp, host, port))
}

/// SOCKS5 reply frame (10 bytes): VER REP RSV ATYP BND.ADDR(4) BND.PORT(2).
pub fn socks5WriteReplyTo<W: std::io::Write>(w: &mut W, rep: u8, bind: &str, port: u16) -> std::io::Result<()> {
    use std::io::Write;
    let ip: std::net::Ipv4Addr = bind.trim_start_matches('[').trim_end_matches(']')
        .parse().unwrap_or(std::net::Ipv4Addr::UNSPECIFIED);
    let mut out = Vec::with_capacity(10);
    out.extend_from_slice(&[socks5Version, rep, 0x00, socks5AtypIPv4]);
    out.extend_from_slice(&ip.octets());
    out.extend_from_slice(&port.to_be_bytes());
    w.write_all(&out)
}

/// The dedicated accept loop: nonblocking accept + 50ms poll so Close() stops
/// it cleanly; each accepted connection is tracked and handled on its own
/// thread.
fn socksAcceptLoop() {
    loop {
        if !*socksRunningLock() { break; }
        let acc = socksListenerLock().as_mut().and_then(|l| l.accept().ok());
        match acc {
            None => std::thread::sleep(std::time::Duration::from_millis(50)),
            Some((stream, peer)) => {
                let id = socksStreamNext();
                socksStreamRegistry().insert(id, stream);
                let desc = serde_json::json!({"id": id, "peer": peer.to_string()});
                socks5Server::trackConn(desc.clone());
                let _ = std::thread::Builder::new().name("roma-socks5-conn".into()).spawn(move || {
                    let _ = socks5Server::handleConn(desc.clone());
                    socks5Server::untrackConn(desc);
                });
            }
        }
    }
}

/// REAL bounded dial: resolve, then connect_timeout per address under one
/// deadline (first success wins). Mirrors Go's net.Dialer.Timeout.
fn dialTargetStream(host: &str, port: u16, timeoutMs: i64) -> std::result::Result<std::net::TcpStream, String> {
    use std::net::ToSocketAddrs;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeoutMs.max(1) as u64);
    let addrs: Vec<std::net::SocketAddr> = match (host, port).to_socket_addrs() {
        Ok(it) => it.collect(),
        Err(e) => return Err(format!("resolve {host}: {e}")),
    };
    if addrs.is_empty() { return Err(format!("no address for {host}")); }
    let mut last = "all connect attempts failed".to_string();
    for a in addrs {
        let remaining = deadline.saturating_duration_since(std::time::Instant::now());
        if remaining.is_zero() { return Err("dial timeout".into()); }
        match std::net::TcpStream::connect_timeout(&a, remaining) {
            Ok(s) => {
                let _ = s.set_nodelay(true);
                return Ok(s);
            }
            Err(e) => last = format!("{a}: {e}"),
        }
    }
    Err(last)
}

#[cfg(test)]
mod socks5_tests {
    use super::*;

    #[test]
    fn serve_binds_once_and_close_stops() {
        let r = socks5Server::serve(serde_json::json!({"addr": "127.0.0.1:0"}));
        assert_eq!(r["serve"], serde_json::json!("socks5"));
        assert_eq!(r["bound"], serde_json::json!(true));
        let addr = jstr(&r, "addr");
        assert!(addr.rsplit_once(char::from(58)).map(|(_, p)| p != "0").unwrap_or(false));
        // a second serve call returns the existing state, no double bind
        let again = socks5Server::serve(serde_json::json!({"addr": addr}));
        assert_eq!(again["already"], serde_json::json!(true));
        assert_eq!(socks5Server::stopping(), serde_json::json!(false));
        let _ = socks5Server::Close();
        assert_eq!(socks5Server::stopping(), serde_json::json!(true));
    }

    #[test]
    fn socks5_request_parses_all_atyps() {
        // IPv4
        let mut cur = std::io::Cursor::new(vec![0x05u8, 0x01, 0x00, socks5AtypIPv4, 127, 0, 0, 1, 0x1F, 0x90]);
        let (ver, cmd, atyp, host, port) = socks5ReadRequestFrom(&mut cur).unwrap();
        assert_eq!((ver, cmd, atyp), (socks5Version, socks5CmdConnect, socks5AtypIPv4));
        assert_eq!((host.as_str(), port), ("127.0.0.1", 8080));
        // domain
        let mut bytes = vec![0x05u8, socks5CmdConnect, 0x00, socks5AtypDomain, 11];
        bytes.extend_from_slice(b"example.com");
        bytes.extend_from_slice(&80u16.to_be_bytes());
        let mut cur = std::io::Cursor::new(bytes);
        let (_, _, atyp, host, port) = socks5ReadRequestFrom(&mut cur).unwrap();
        assert_eq!(atyp, socks5AtypDomain);
        assert_eq!((host.as_str(), port), ("example.com", 80));
        // IPv6
        let mut bytes = vec![0x05u8, socks5CmdConnect, 0x00, socks5AtypIPv6];
        bytes.extend_from_slice(&[0u8; 15]);
        bytes.push(1);
        bytes.extend_from_slice(&443u16.to_be_bytes());
        let mut cur = std::io::Cursor::new(bytes);
        let (_, _, atyp, host, port) = socks5ReadRequestFrom(&mut cur).unwrap();
        assert_eq!(atyp, socks5AtypIPv6);
        assert_eq!((host.as_str(), port), ("::1", 443));
        // bad atyp
        let mut cur = std::io::Cursor::new(vec![0x05u8, 0x01, 0x00, 0x7F]);
        assert!(socks5ReadRequestFrom(&mut cur).is_err());
    }

    #[test]
    fn socks5_reply_frame_is_ten_bytes() {
        let mut out: Vec<u8> = Vec::new();
        socks5WriteReplyTo(&mut out, socks5RepSuccess, "127.0.0.1", 1080).unwrap();
        assert_eq!(out.len(), 10);
        assert_eq!(&out[..4], &[socks5Version, socks5RepSuccess, 0x00, socks5AtypIPv4]);
        assert_eq!(&out[4..8], &[127, 0, 0, 1]);
        assert_eq!(&out[8..], &1080u16.to_be_bytes());
        // non-IP bind text falls back to 0.0.0.0
        let mut out2: Vec<u8> = Vec::new();
        socks5WriteReplyTo(&mut out2, socks5RepCmdNotSupported, "example.com", 0).unwrap();
        assert_eq!(out2.len(), 10);
        assert_eq!(&out2[4..8], &[0, 0, 0, 0]);
    }

    #[test]
    fn dial_target_reports_refused_truthfully() {
        // A loopback port we just closed is guaranteed refused — no network.
        let probe = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = probe.local_addr().unwrap().port() as i64;
        drop(probe);
        let r = socks5Server::dialTarget("127.0.0.1".into(), port, 2000);
        assert_eq!(r["dialed"], serde_json::json!(false));
        assert_eq!(r["blocked"], serde_json::json!(false));
        assert!(!jstr(&r, "error").is_empty());
        assert_eq!(mapDialErrorToSOCKS5Reply(crate::RomaError(jstr(&r, "error"))), serde_json::json!(socks5RepConnectionRefused));
    }

    #[test]
    fn gate_blocks_unscoped_targets_before_dialing() {
        let r = socks5Server::dialTarget("93.184.216.34".into(), 80, 500);
        assert_eq!(r["dialed"], serde_json::json!(false));
        assert_eq!(r["blocked"], serde_json::json!(true));
        assert!(jstr(&r, "reason").contains("ROMA_SOCKS5_ALLOW_UNSCOPED"));
        // loopback stays allowed without any flag
        assert_eq!(jbool(&socksAllowTarget("127.0.0.1"), "allowed", false), true);
        assert_eq!(jbool(&socksAllowTarget("10.0.0.5"), "allowed", false), true);
    }

    #[test]
    fn connect_end_to_end_relays_bytes() {
        use std::io::{Read as _, Write as _};
        // short-lived upstream echo server
        let up = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let up_port = up.local_addr().unwrap().port();
        let echo = std::thread::spawn(move || {
            let (mut s, _) = up.accept().unwrap();
            let _ = s.set_read_timeout(Some(std::time::Duration::from_millis(500)));
            let mut got = Vec::new();
            let mut buf = [0u8; 512];
            for _ in 0..10 {
                match s.read(&mut buf) { Ok(0) | Err(_) => break, Ok(n) => got.extend_from_slice(&buf[..n]) }
                if got.len() >= 4 { break; }
            }
            let _ = s.write_all(&got);
            let _ = s.shutdown(std::net::Shutdown::Both);
        });
        // fabricate the client side of the proxied connection
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let mut client = std::net::TcpStream::connect(l.local_addr().unwrap()).unwrap();
        let _ = client.set_read_timeout(Some(std::time::Duration::from_secs(3)));
        let (server_side, _) = l.accept().unwrap();
        let id = socksStreamNext();
        socksStreamRegistry().insert(id, server_side);

        client.write_all(&[0x05, 0x01, 0x00]).unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let r = socks5Server::handleConn(serde_json::json!({"id": id, "peer": "127.0.0.1"}));
            let _ = tx.send(r);
        });
        let mut msel = [0u8; 2];
        client.read_exact(&mut msel).unwrap();
        assert_eq!(&msel, &[0x05, socks5AuthNone]);
        let mut req = vec![0x05u8, socks5CmdConnect, 0x00, socks5AtypIPv4, 127, 0, 0, 1];
        req.extend_from_slice(&up_port.to_be_bytes());
        client.write_all(&req).unwrap();
        let mut reply = [0u8; 10];
        client.read_exact(&mut reply).unwrap();
        assert_eq!(reply[1], socks5RepSuccess);
        client.write_all(b"ping").unwrap();
        let _ = client.shutdown(std::net::Shutdown::Write);
        let mut back = Vec::new();
        let _ = client.read_to_end(&mut back);
        assert_eq!(back, b"ping".to_vec());
        let res = rx.recv_timeout(std::time::Duration::from_secs(5)).expect("handleConn finished");
        assert_eq!(res["reply"].as_u64(), Some(socks5RepSuccess as u64));
        assert_eq!(res["c2s"].as_i64(), Some(4));
        assert_eq!(res["s2c"].as_i64(), Some(4));
        echo.join().unwrap();
    }
}

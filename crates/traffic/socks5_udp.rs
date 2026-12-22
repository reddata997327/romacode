// Ported from `traffic/socks5_udp.go` (444 Go LOC).
// Internal deps: egress
// Std/external deps: context, binary, errors, fmt, slog, net, url, strconv
// STATUS: partial implementation - core bodies ported; 7 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, indexLock, tamperHooksLock, upstreamProxyLock, rewriteRulesLock, runningLock, tunnelLock, exchangeLock, seqLock, socksRunningLock, socksConnsLock, socksCaptureLock, streamLock, upstreamCheckLock, toolProxyCheckLock, proxyBindLock};
#[derive(Debug, Clone, Default)]
pub struct RawUDPCapture {
    pub AssociationID: String,
    pub Host: String,
    pub Port: i64,
    pub Direction: serde_json::Value,
    pub Timestamp: String,
    pub Payload: Vec<u8>,
}

// methods on `socks5Server` (defined in another file of this package): newUDPAssociationID(), handleUDPAssociate(), acceptClientUDPSource(), resolveAndPaceUDP4(), recordUDPCapture()

    pub fn parseSOCKS5UDPHeader(_pkt: Vec<u8>) -> serde_json::Value {
        // SOCKS5 UDP request header: RSV(2) FRAG(1) ATYP(1) ADDR PORT.
        if _pkt.len() < 4 { return err_obj("packet too short"); }
        let atyp = _pkt[3];
        let mut pos = 4usize;
        let host = match atyp {
            0x01 => { if _pkt.len() < pos + 4 { return err_obj("short ipv4"); }
                let ip = std::net::Ipv4Addr::new(_pkt[pos], _pkt[pos+1], _pkt[pos+2], _pkt[pos+3]); pos += 4; ip.to_string() }
            0x03 => { let l = _pkt[pos] as usize; pos += 1;
                if _pkt.len() < pos + l { return err_obj("short domain"); }
                let d = String::from_utf8_lossy(&_pkt[pos..pos+l]).into_owned(); pos += l; d }
            0x04 => { if _pkt.len() < pos + 16 { return err_obj("short ipv6"); }
                let mut b = [0u8; 16]; b.copy_from_slice(&_pkt[pos..pos+16]); pos += 16;
                std::net::Ipv6Addr::from(b).to_string() }
            _ => return err_obj("bad atyp"),
        };
        if _pkt.len() < pos + 2 { return err_obj("short port"); }
        let port = ((_pkt[pos] as u16) << 8) | _pkt[pos+1] as u16;
        serde_json::json!({"atyp": atyp, "host": host, "port": port, "payload_len": _pkt.len() - pos - 2})
    }

    pub fn buildSOCKS5UDPPacket(_host: String, _port: i64, _payload: Vec<u8>) -> serde_json::Value {
        // Build a SOCKS5 UDP header + payload.
        let mut out = vec![0u8, 0u8, 0u8];
        if let Ok(v4) = _host.parse::<std::net::Ipv4Addr>() {
            out.push(0x01);
            out.extend_from_slice(&v4.octets());
        } else if let Ok(v6) = _host.parse::<std::net::Ipv6Addr>() {
            out.push(0x04);
            out.extend_from_slice(&v6.octets());
        } else {
            out.push(0x03);
            out.push(_host.len() as u8);
            out.extend_from_slice(_host.as_bytes());
        }
        out.extend_from_slice(&(_port as u16).to_be_bytes());
        out.extend_from_slice(&_payload);
        serde_json::json!(out)
    }

// var fallbackUDPAssocSeq atomic.Int64 - package-level var, see Go source
// var n int64 - package-level var, see Go source
// var expectedClientIP net.IP - package-level var, see Go source
// var closeOnce sync.Once - package-level var, see Go source
// var idleTimer *time.Timer - package-level var, see Go source
// var wg sync.WaitGroup - package-level var, see Go source
// var discard [64]byte - package-level var, see Go source

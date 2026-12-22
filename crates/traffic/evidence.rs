// Ported from `traffic/evidence.go` (207 Go LOC).
// Std/external deps: bufio, bytes, context, sha256, sql, hex, errors, fmt
// STATUS: partial implementation - core bodies ported; 8 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, indexLock, tamperHooksLock, upstreamProxyLock, rewriteRulesLock, runningLock, tunnelLock, exchangeLock, seqLock, socksRunningLock, socksConnsLock, socksCaptureLock, streamLock, upstreamCheckLock, toolProxyCheckLock, proxyBindLock};
#[derive(Debug, Clone, Default)]
pub struct EvidenceExchange {
    pub TS: i64,
    pub Status: i64,
}

// methods on `Traffic` (defined in another file of this package): ExchangeExists(), ReadEvidence(), readEvidence(), LatestProbeResponse()

    pub fn splitLegacyEvidence(_raw: Vec<u8>) -> serde_json::Value {
        // Legacy evidence blob: head CRLFCRLF body.
        let mut sep = None;
        for i in 0.._raw.len().saturating_sub(3) {
            if _raw[i] == 13 && _raw[i+1] == 10 && _raw[i+2] == 13 && _raw[i+3] == 10 { sep = Some(i); break; }
        }
        match sep {
            Some(i) => serde_json::json!({
                "head": String::from_utf8_lossy(&_raw[..i]).to_string(),
                "body_len": _raw.len() - i - 4,
            }),
            None => serde_json::json!({"head": String::from_utf8_lossy(&_raw).to_string(), "body_len": 0}),
        }
    }

// var one int - package-level var, see Go source
// var legacy string - package-level var, see Go source
// var head strings.Builder - package-level var, see Go source
// var matchID string - package-level var, see Go source
// var st int - package-level var, see Go source
// var ln int64 - package-level var, see Go source
// var resp []byte - package-level var, see Go source
// var respBlob sql.NullString - package-level var, see Go source

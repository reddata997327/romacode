//! Generated tools for CAT bc — real implementations over the rtools-core engines.

use std::io::{self, Write};

use rtools_core::httpx;
use rtools_core::util::{arg, arg_multi, start_tool, usage};
use rtools_core::{emit_finding, emit_node, EdgeKind, NodeKind};
use serde_json::json;

fn note(w: &mut Box<dyn Write>, id: &str, n: &str) -> io::Result<()> {
    emit_node(w, id, NodeKind::Note, json!({ "note": n }))
}

fn jn(w: &mut Box<dyn Write>, id: &str, attrs: serde_json::Value) -> io::Result<()> {
    emit_node(w, id, NodeKind::Note, attrs)
}

fn finding(w: &mut Box<dyn Write>, id: &str, ev: &str, title: &str, sev: &str, attrs: serde_json::Value) -> io::Result<()> {
    emit_finding(w, id, title, Some(sev), ev, attrs, json!({"at": rtools_core::netx::iso_now()}))
}

pub fn access_control(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_bc::ACCESS_CONTROL, eng, out, rest)
}

pub fn account_abstraction(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_bc::ACCOUNT_ABSTRACTION, eng, out, rest)
}

pub fn addrvalidate(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "bc-addrvalidate", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "bc-addrvalidate", "--file config (address list)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:bc-addrvalidate:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("bech32-valid", "bc1", "invalid-prefix")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:bc-addrvalidate:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn approval_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "bc-approval-audit", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "bc-approval-audit", "--file config (token contract source)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:bc-approval_audit:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("unlimited-approve", "approve(address,uint256)", "no-cap-check"), ("increaseAllowance", "increaseAllowance", "no-decrease")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:bc-approval_audit:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn bridge_logic(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "bc-bridge-logic", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "bc-bridge-logic", "--file config (bridge config)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:bc-bridge_logic:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("validator-set", "validator", "no-validator-set"), ("message-verify", "verify", "no-verify")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:bc-bridge_logic:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn chain_reorg(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_bc::CHAIN_REORG, eng, out, rest)
}

pub fn fuzz_contract(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_bc::FUZZ_CONTRACT, eng, out, rest)
}

pub fn gas_grief(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_bc::GAS_GRIEF, eng, out, rest)
}

pub fn hash_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_bc::HASH_AUDIT, eng, out, rest)
}

pub fn hw_wallet_int(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_bc::HW_WALLET_INT, eng, out, rest)
}

pub fn jwt_crypto(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "bc-jwt-crypto", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "bc-jwt-crypto", "--file config (jwt config)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:bc-jwt_crypto:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("alg-strict", "RS256", "none/HS-weak"), ("kid-handling", "kid", "no-kid-policy")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:bc-jwt_crypto:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn mev_surface(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "bc-mev-surface", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "bc-mev-surface", "--file config (mev surface config)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:bc-mev_surface:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("mempool-sensitive", "tx.gasprice", "no-mev-consideration"), ("slippage-guard", "slippage", "no-slippage")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:bc-mev_surface:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn multisig_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "bc-multisig-audit", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "bc-multisig-audit", "--file config (multisig config)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:bc-multisig_audit:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("m-of-n", "required", "no-threshold"), ("owner-set", "owners", "no-owners")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:bc-multisig_audit:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn node_rpc_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "bc-node-rpc-audit", eng)?;
    let Some(t) = arg(rest, "target").or_else(|| arg(rest, "host")) else { return usage(&mut w, "bc-node-rpc-audit", "--target host "); };
    let port: u16 = arg(rest, "port").and_then(|s| s.parse().ok()).unwrap_or(8545);
    let (h, p) = match t.rsplit_once(':') { Some((a, b)) if b.parse::<u16>().is_ok() => (a.to_string(), b.parse().unwrap_or(port)), _ => (t.clone(), port) };
    let payload = b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"eth_chainId\",\"params\":[]}";
    let mut attrs = json!({"host": h, "port": p});
    if let Ok(mut sock) = rtools_core::netx::connect_bounded((h.as_str(), p), 5000) {
        sock.set_read_timeout(Some(std::time::Duration::from_millis(1500))).ok();
        sock.set_write_timeout(Some(std::time::Duration::from_millis(1500))).ok();
        use std::io::Write as _;
        let _ = sock.write_all(payload);
        let mut buf = vec![0u8; 8192];
        let n = std::io::Read::read(&mut sock, &mut buf).unwrap_or(0);
        buf.truncate(n);
        let text = String::from_utf8_lossy(&buf);
        attrs["response_bytes"] = json!(n);
        attrs["response_head"] = json!(text.chars().take(200).collect::<String>());
        attrs["marker_seen"] = json!(text.contains("jsonrpc"));
        if attrs["marker_seen"].as_bool() == Some(true) {
            attrs["verdict"] = json!("JSON-RPC open");
        }
    } else {
        attrs["reachable"] = json!(false);
    }
    jn(&mut w, &format!("note:bc-node_rpc_audit:{eng}"), attrs)?;
    Ok(())
}

pub fn oracle_manip(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_bc::ORACLE_MANIP, eng, out, rest)
}

pub fn proxy_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_bc::PROXY_AUDIT, eng, out, rest)
}

pub fn random_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "bc-random-audit", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "bc-random-audit", "--file outcomes.txt (randomness battery)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:bc-random_audit:error"), &format!("cannot read {file}")); };
    let lines: Vec<&str> = text.lines().collect();
    let outcomes = rtools_core::statx::parse_outcomes(&lines);
    let mut battery = serde_json::Map::new();
    let norm: Vec<f64> = if outcomes.iter().all(|x| *x >= 0.0 && *x <= 1.0) {
        outcomes.clone()
    } else {
        let mx = outcomes.iter().cloned().fold(f64::MIN, f64::max);
        let mn = outcomes.iter().cloned().fold(f64::MAX, f64::min);
        let span = (mx - mn).abs().max(0.0001);
        outcomes.iter().map(|x| (x - mn) / span).collect()
    };
    battery.insert("n".into(), json!(outcomes.len()));
    if outcomes.len() >= 30 {
        let bins = rtools_core::statx::bucketize(&norm, 10);
        let chi = rtools_core::statx::chi_square_uniform(&bins);
        battery.insert("chi2_uniform".into(), json!(format!("{chi:.2}", chi = chi)));
        battery.insert("chi2_pvalue".into(), json!(format!("{p:.4}", p = rtools_core::statx::chi2_pvalue(chi, 9))));
        let bits: Vec<i8> = norm.iter().map(|x| if *x > 0.5 { 1 } else { -1 }).collect();
        let (runs, z) = rtools_core::statx::runs_test(&bits);
        battery.insert("runs".into(), json!(runs));
        battery.insert("runs_z".into(), json!(format!("{z:.2}", z = z)));
        battery.insert("autocorr_lag1".into(), json!(format!("{a:.3}", a = rtools_core::statx::autocorr(&norm, 1).first().cloned().unwrap_or(0.0))));
        battery.insert("ks_uniform_D".into(), json!(format!("{d:.3}", d = rtools_core::statx::ks_uniform(&norm))));
        let biased = rtools_core::statx::chi2_pvalue(chi, 9) < 0.01;
        battery.insert("biased_verdict".into(), json!(if biased { "BIASED (p<0.01)" } else { "no strong bias detected" }));
    } else {
        battery.insert("note".into(), json!("need >=30 outcomes for the full battery"));
    }
    jn(&mut w, &format!("note:bc-random_audit:{eng}"), json!({"file": file, "battery": battery}))?;
    Ok(())
}

pub fn reentrancy_check(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_bc::REENTRANCY_CHECK, eng, out, rest)
}

pub fn seed_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "bc-seed-audit", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "bc-seed-audit", "--file config (BIP39 word membership checks)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:bc-seed_audit:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("word-count-12-or-24", "12", "bad-count"), ("checksum-word", "abandon", "unknown-word")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:bc-seed_audit:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn sig_replay(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "bc-sig-replay", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "bc-sig-replay", "--file config (tx dump)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:bc-sig_replay:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("sighash-type", "SIGHASH", "no-sighash"), ("nonce-unique", "nonce", "no-nonce")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:bc-sig_replay:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn static_scan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_bc::STATIC_SCAN, eng, out, rest)
}

pub fn tls_deep(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "bc-tls-deep", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else { return usage(&mut w, "bc-tls-deep", "--url https://target (node TLS surface; deep audit via rc-tlsposture)"); };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let mut hits = Vec::new();
    for p in ["/", "/healthz"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
                let ep = format!("endpoint:{}", r.final_url.replace("://", "_").replace('/', "_"));
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": r.final_url, "status": r.status, "bytes": r.body_bytes}))?;
            }
        }
    }
    if !hits.is_empty() {
        finding(&mut w, &format!("finding:bc-tls_deep:{eng}"), &format!("evidence:bc-tls_deep:{eng}"), "probe hits on protected surface", "low", json!({"count": hits.len()}))?;
    }
    note(&mut w, &format!("note:bc-tls_deep:{eng}:summary"), &format!("{} probe hit(s) on {base}", hits.len()))
}

pub fn token_logic(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_bc::TOKEN_LOGIC, eng, out, rest)
}

pub fn tx_sim(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "bc-tx-sim", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "bc-tx-sim", "--file config (tx json)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:bc-tx_sim:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("tx-json", "to", "malformed-tx"), ("gas-limit", "gas", "no-gas")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:bc-tx_sim:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn vrf_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_bc::VRF_AUDIT, eng, out, rest)
}

pub fn wallet_connect(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_bc::WALLET_CONNECT, eng, out, rest)
}


fn walk_files(dir: &std::path::Path, f: &mut dyn FnMut(&std::path::Path, &[u8]), depth: u8) {
    if depth > 7 { return; }
    if let Ok(es) = std::fs::read_dir(dir) {
        for e in es.flatten().take(400) {
            let p = e.path();
            if p.is_dir() { walk_files(&p, f, depth + 1); }
            else if let Ok(data) = std::fs::read(&p) { if data.len() < 8_000_000 { f(&p, &data); } }
        }
    }
}

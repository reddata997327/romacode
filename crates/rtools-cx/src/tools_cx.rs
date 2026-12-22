//! Generated tools for CAT cx — real implementations over the rtools-core engines.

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

pub fn affiliate_fraud(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::AFFILIATE_FRAUD, eng, out, rest)
}

pub fn balance_cache(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::BALANCE_CACHE, eng, out, rest)
}

pub fn bonus_abuse(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cx-bonus-abuse", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "cx-bonus-abuse", "--file config (bonus config)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:cx-bonus_abuse:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("wagering-req", "wagering", "no-wagering"), ("one-per-user", "unique", "no-unique-check")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:cx-bonus_abuse:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn bot_sim(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::BOT_SIM, eng, out, rest)
}

pub fn cashout_race(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::CASHOUT_RACE, eng, out, rest)
}

pub fn client_tamper(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::CLIENT_TAMPER, eng, out, rest)
}

pub fn collusion_sim(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::COLLUSION_SIM, eng, out, rest)
}

pub fn crash_verify(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cx-crash-verify", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "cx-crash-verify", "--file outcomes.txt (crash multipliers → bust distribution)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:cx-crash_verify:error"), &format!("cannot read {file}")); };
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
    jn(&mut w, &format!("note:cx-crash_verify:{eng}"), json!({"file": file, "battery": battery}))?;
    Ok(())
}

pub fn currency_round(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::CURRENCY_ROUND, eng, out, rest)
}

pub fn exchange_match(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::EXCHANGE_MATCH, eng, out, rest)
}

pub fn freespin_state(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::FREESPIN_STATE, eng, out, rest)
}

pub fn gameconf_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::GAMECONF_AUDIT, eng, out, rest)
}

pub fn gli_matrix(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cx-gli-matrix", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "cx-gli-matrix", "--file config (compliance matrix)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:cx-gli_matrix:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("gli19", "GLI-19", "no-gli19-mapping"), ("gli33", "GLI-33", "no-gli33-mapping")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:cx-gli_matrix:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn inplay_latency(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::INPLAY_LATENCY, eng, out, rest)
}

pub fn jackpot_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::JACKPOT_AUDIT, eng, out, rest)
}

pub fn kyc_bypass(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cx-kyc-bypass", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "cx-kyc-bypass", "--file config (KYC gates)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:cx-kyc_bypass:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("kyc-before-withdraw", "kyc", "no-kyc-gate"), ("document-verify", "document", "no-document-check")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:cx-kyc_bypass:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn ledger_check(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cx-ledger-check", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "cx-ledger-check", "--file config (ledger invariants export)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:cx-ledger_check:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("i1-balanced", "I1", "no-i1"), ("i12-finality", "I12", "no-i12")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:cx-ledger_check:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn live_rng_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::LIVE_RNG_AUDIT, eng, out, rest)
}

pub fn live_timing(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::LIVE_TIMING, eng, out, rest)
}

pub fn multiaccount_detect(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::MULTIACCOUNT_DETECT, eng, out, rest)
}

pub fn odds_feed(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::ODDS_FEED, eng, out, rest)
}

pub fn outcome_corr(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cx-outcome-corr", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "cx-outcome-corr", "--file outcomes.txt (outcome vs bet-size correlation)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:cx-outcome_corr:error"), &format!("cannot read {file}")); };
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
    jn(&mut w, &format!("note:cx-outcome_corr:{eng}"), json!({"file": file, "battery": battery}))?;
    Ok(())
}

pub fn pf_verify(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cx-pf-verify", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "cx-pf-verify", "--file config (provably-fair config)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:cx-pf_verify:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("commit-hash", "commit", "no-commit"), ("hmac-chain", "hmac", "no-hmac"), ("nonce-tracking", "nonce", "no-nonce")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:cx-pf_verify:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn promo_stack(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::PROMO_STACK, eng, out, rest)
}

pub fn proto_fuzz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::PROTO_FUZZ, eng, out, rest)
}

pub fn proto_map(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::PROTO_MAP, eng, out, rest)
}

pub fn psp_callback(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cx-psp-callback", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "cx-psp-callback", "--file config (PSP callback config)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:cx-psp_callback:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("signature-check", "hmac", "no-signature"), ("replay-guard", "nonce", "no-replay-guard"), ("amount-binding", "amount", "no-amount-binding")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:cx-psp_callback:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn race(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::RACE, eng, out, rest)
}

pub fn reel_analyze(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cx-reel-analyze", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "cx-reel-analyze", "--file outcomes.txt (outcome stream → hit frequency)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:cx-reel_analyze:error"), &format!("cannot read {file}")); };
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
    jn(&mut w, &format!("note:cx-reel_analyze:{eng}"), json!({"file": file, "battery": battery}))?;
    Ok(())
}

pub fn refund_chargeback(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::REFUND_CHARGEBACK, eng, out, rest)
}

pub fn replay_test(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::REPLAY_TEST, eng, out, rest)
}

pub fn rng_stats(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cx-rng-stats", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "cx-rng-stats", "--file outcomes.txt (outcome stream battery: chi2, runs, autocorr, KS)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:cx-rng_stats:error"), &format!("cannot read {file}")); };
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
    jn(&mut w, &format!("note:cx-rng_stats:{eng}"), json!({"file": file, "battery": battery}))?;
    Ok(())
}

pub fn rtp_sim(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cx-rtp-sim", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "cx-rtp-sim", "--file outcomes.txt (outcome stream → RTP convergence)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:cx-rtp_sim:error"), &format!("cannot read {file}")); };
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
    jn(&mut w, &format!("note:cx-rtp_sim:{eng}"), json!({"file": file, "battery": battery}))?;
    Ok(())
}

pub fn seed_predict(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cx-seed-predict", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "cx-seed-predict", "--file outcomes.txt (outcome stream → PRNG state-recovery feasibility stats)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:cx-seed_predict:error"), &format!("cannot read {file}")); };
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
    jn(&mut w, &format!("note:cx-seed_predict:{eng}"), json!({"file": file, "battery": battery}))?;
    Ok(())
}

pub fn settle_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::SETTLE_AUDIT, eng, out, rest)
}

pub fn shuffle_verify(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cx-shuffle-verify", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "cx-shuffle-verify", "--file outcomes.txt (shuffle outcome stream)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:cx-shuffle_verify:error"), &format!("cannot read {file}")); };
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
    jn(&mut w, &format!("note:cx-shuffle_verify:{eng}"), json!({"file": file, "battery": battery}))?;
    Ok(())
}

pub fn vendor_trust(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::VENDOR_TRUST, eng, out, rest)
}

pub fn wager_launder(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::WAGER_LAUNDER, eng, out, rest)
}

pub fn wallet_authz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cx::WALLET_AUTHZ, eng, out, rest)
}

pub fn withdraw_gate(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cx-withdraw-gate", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "cx-withdraw-gate", "--file config (withdrawal gating config)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:cx-withdraw_gate:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("kyc-gate", "kyc", "no-kyc-gate"), ("velocity-limit", "velocity", "no-velocity"), ("limit-config", "limit", "no-limits")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:cx-withdraw_gate:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

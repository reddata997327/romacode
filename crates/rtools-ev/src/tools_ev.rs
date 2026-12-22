//! Generated tools for CAT ev — real implementations over the rtools-core engines.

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

pub fn alert_fidelity(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ev::ALERT_FIDELITY, eng, out, rest)
}

pub fn amsi_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ev-amsi-lab", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "ev-amsi-lab", "--file config (script content)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:ev-amsi_lab:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("amsi-bypass-patterns", "amsiInitFailed", "no-amsi-patterns")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:ev-amsi_lab:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn av_check(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ev::AV_CHECK, eng, out, rest)
}

pub fn behavior_coverage(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ev::BEHAVIOR_COVERAGE, eng, out, rest)
}

pub fn detection_gap_map(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ev::DETECTION_GAP_MAP, eng, out, rest)
}

pub fn domain_rep(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ev-domain-rep", eng)?;
    let Some(domain) = arg(rest, "domain").or_else(|| arg(rest, "target")) else { return usage(&mut w, "ev-domain-rep", "--domain example.com (domain rep context)"); };
    let mut recs_out = Vec::new();
    for t in [rtools_core::dnsx::A, rtools_core::dnsx::TXT] {
        for r in rtools_core::dnsx::query_any(&domain, t) {
            recs_out.push(json!({"type": r.kind(), "value": r.data, "ttl": r.ttl}));
        }
    }
    jn(&mut w, &format!("note:ev-domain_rep:{eng}"), json!({"domain": domain, "records": recs_out}))?;
    Ok(())
}

pub fn edr_health(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ev::EDR_HEALTH, eng, out, rest)
}

pub fn egress_map(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ev-egress-map", eng)?;
    let targets: Vec<String> = arg_multi(rest, "target").into_iter().flat_map(|t| t.split(',').map(String::from).collect::<Vec<_>>()).collect();
    if targets.is_empty() { return usage(&mut w, "ev-egress-map", "--target host (egress probe targets)"); }
    let mut found = Vec::new();
    for t in &targets {
        let ips = rtools_core::scanx::expand_target(t, 8);
        for ip in &ips {
            for p in [80, 443, 53, 465, 587, 21, 22] {
                if let Some(b) = rtools_core::scanx::banner_grab(*ip, p, 1200) {
                    found.push(json!({"ip": ip.to_string(), "port": p, "banner_head": b.chars().take(140).collect::<String>(), "service": rtools_core::scanx::port_service(p)}));
                    let ep = format!("endpoint:{}:{}", ip, p);
                    emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"addr": ip.to_string(), "port": p, "banner_head": b.chars().take(140).collect::<String>()}))?;
                }
            }
        }
    }
    if !found.is_empty() {
        finding(&mut w, &format!("finding:ev-egress_map:{eng}"), &format!("evidence:ev-egress_map:{eng}"), "exposed services identified", "low", json!({"count": found.len()}))?;
    }
    note(&mut w, &format!("note:ev-egress_map:{eng}:summary"), &format!("{} banner(s) captured", found.len()))
}

pub fn entropy_analysis(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ev::ENTROPY_ANALYSIS, eng, out, rest)
}

pub fn etw_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ev::ETW_AUDIT, eng, out, rest)
}

pub fn jitter_profiles(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ev-jitter-profiles", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "ev-jitter-profiles", "--file outcomes.txt (beacon timing samples)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:ev-jitter_profiles:error"), &format!("cannot read {file}")); };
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
    jn(&mut w, &format!("note:ev-jitter_profiles:{eng}"), json!({"file": file, "battery": battery}))?;
    Ok(())
}

pub fn log_coverage(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ev::LOG_COVERAGE, eng, out, rest)
}

pub fn macro_obfusc_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ev-macro-obfusc-lab", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ev-macro_obfusc_lab-{}.txt", rtools_core::netx::unix_now());
    let content = format!("macro obfuscation awareness lab for {name}: string-concat + char-codes variants for detection training\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ev-macro_obfusc_lab:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn opsec_review(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ev-opsec-review", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ev-opsec_review-{}.txt", rtools_core::netx::unix_now());
    let content = format!("OPSEC review checklist for {name}:\n[ ] DNS/logs scrubbed\n[ ] payload entropy within baseline\n[ ] timing jittered\n[ ] error-path cleanup\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ev-opsec_review:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn packer_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ev::PACKER_LAB, eng, out, rest)
}

pub fn polyglot_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ev::POLYGLOT_LAB, eng, out, rest)
}

pub fn purple_plan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ev-purple-plan", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ev-purple_plan-{}.txt", rtools_core::netx::unix_now());
    let content = format!("purple-team plan for {name}:\n1. red: technique X\n2. blue: expected telemetry\n3. validate: sigma rule\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ev-purple_plan:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn redirector_check(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ev-redirector-check", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "ev-redirector-check", "--file config (redirector config)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:ev-redirector_check:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("redirector-targets", "redirect", "no-redirectors"), ("domain-front", "front", "no-fronting")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:ev-redirector_check:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn sandbox_evasion_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ev::SANDBOX_EVASION_AUDIT, eng, out, rest)
}

pub fn siem_latency(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ev::SIEM_LATENCY, eng, out, rest)
}

pub fn sigma_runner(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ev::SIGMA_RUNNER, eng, out, rest)
}

pub fn signature_coverage(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ev::SIGNATURE_COVERAGE, eng, out, rest)
}

pub fn string_obf(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ev::STRING_OBF, eng, out, rest)
}

pub fn syscall_visibility(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ev::SYSCALL_VISIBILITY, eng, out, rest)
}

pub fn traffic_parity(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ev::TRAFFIC_PARITY, eng, out, rest)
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

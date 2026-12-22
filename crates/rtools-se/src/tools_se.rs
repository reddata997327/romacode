//! Generated tools for CAT se — real implementations over the rtools-core engines.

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

pub fn awareness_content(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "se-awareness-content", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/se-awareness_content-{}.txt", rtools_core::netx::unix_now());
    let content = format!("awareness micro-lesson for {name}:\n- spot the urgency pattern\n- verify sender domain\n- report button usage\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:se-awareness_content:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn badge_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_se::BADGE_AUDIT, eng, out, rest)
}

pub fn breach_persona_check(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_se::BREACH_PERSONA_CHECK, eng, out, rest)
}

pub fn camera_coverage(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "se-camera-coverage", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/se-camera_coverage-{}.txt", rtools_core::netx::unix_now());
    let content = format!("camera coverage review for {name}:\n[ ] entrances\n[ ] blind spots\n[ ] retention\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:se-camera_coverage:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn campaign(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "se-campaign", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/se-campaign-{}.txt", rtools_core::netx::unix_now());
    let content = format!("phishing-sim campaign plan for {name} (authorized):\n- template family: credential-harvest-sim\n- audience: [redacted]\n- tracking: per-recipient id\n- review before delivery\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:se-campaign:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn drop_usb_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_se::DROP_USB_LAB, eng, out, rest)
}

pub fn exec_exposure(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_se::EXEC_EXPOSURE, eng, out, rest)
}

pub fn landing_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "se-landing-lab", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/se-landing_lab-{}.txt", rtools_core::netx::unix_now());
    let content = format!("<!doctype html><html><head><title>Awareness Portal — {name}</title></head><body><h1>Authorized Phishing Simulation</h1><p>This page is part of a security awareness exercise for {name}. No credentials are collected.</p></body></html>");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:se-landing_lab:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn lock_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "se-lock-audit", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/se-lock_audit-{}.txt", rtools_core::netx::unix_now());
    let content = format!("lock audit checklist for {name}:\n[ ] default codes\n[ ] latch vs deadlock\n[ ] key control\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:se-lock_audit:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn mail_forge(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "se-mail-forge", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/se-mail_forge-{}.txt", rtools_core::netx::unix_now());
    let content = format!("RFC822 template for {name} (authorized sim):\nFrom: it-support@{name}\nSubject: Action required: password expiry\n\nHi {name}, please verify your credentials at the awareness-portal.\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:se-mail_forge:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn org_culture_intel(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "se-org-culture-intel", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "se-org-culture-intel", "--file config (culture survey)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:se-org_culture_intel:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("reporting-channel", "report", "no-report-channel"), ("training-schedule", "training", "no-training")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:se-org_culture_intel:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn physical_survey(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "se-physical-survey", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/se-physical_survey-{}.txt", rtools_core::netx::unix_now());
    let content = format!("physical security survey checklist for {name}:\n[ ] badge readers\n[ ] tailgating exposure\n[ ] clean-desk\n[ ] visitor escort\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:se-physical_survey:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn pretext_doc(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "se-pretext-doc", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/se-pretext_doc-{}.txt", rtools_core::netx::unix_now());
    let content = format!("pretext document template for {name} (authorized): memo-header, tracking-id, watermark\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:se-pretext_doc:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn qr_campaign(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "se-qr-campaign", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/se-qr_campaign-{}.txt", rtools_core::netx::unix_now());
    let content = format!("QR campaign plan for {name}:\n- encode tracking url\n- print material review\n- authorized premises only\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:se-qr_campaign:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn report_metrics(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_se::REPORT_METRICS, eng, out, rest)
}

pub fn smishing_sim(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "se-smishing-sim", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/se-smishing_sim-{}.txt", rtools_core::netx::unix_now());
    let content = format!("smishing sim template for {name}:
{{{name}}} security: unusual sign-in detected. Review: <tracking-url> (authorized sim)
");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:se-smishing_sim:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn tailgate_test(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_se::TAILGATE_TEST, eng, out, rest)
}

pub fn target_profile(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_se::TARGET_PROFILE, eng, out, rest)
}

pub fn vishing_script(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "se-vishing-script", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/se-vishing_script-{}.txt", rtools_core::netx::unix_now());
    let content = format!("vishing script for {name} (authorized sim):\n1. intro + consent\n2. pretext: IT verification\n3. measure: did target verify via official portal?\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:se-vishing_script:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn visitor_proc_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "se-visitor-proc-audit", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/se-visitor_proc_audit-{}.txt", rtools_core::netx::unix_now());
    let content = format!("visitor process audit for {name}:\n[ ] escort policy\n[ ] badge return\n[ ] log review\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:se-visitor_proc_audit:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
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

//! Generated tools for CAT mb — real implementations over the rtools-core engines.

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

pub fn apk_dynamic(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::APK_DYNAMIC, eng, out, rest)
}

pub fn apk_pinning(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::APK_PINNING, eng, out, rest)
}

pub fn apk_repack_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::APK_REPACK_LAB, eng, out, rest)
}

pub fn apk_secrets(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::APK_SECRETS, eng, out, rest)
}

pub fn apk_static(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::APK_STATIC, eng, out, rest)
}

pub fn apk_taint(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::APK_TAINT, eng, out, rest)
}

pub fn appclip_ext(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::APPCLIP_EXT, eng, out, rest)
}

pub fn clipboard_sensor(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::CLIPBOARD_SENSOR, eng, out, rest)
}

pub fn config_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::CONFIG_AUDIT, eng, out, rest)
}

pub fn deeplink_fuzz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "mb-deeplink-fuzz", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/mb-deeplink_fuzz-{}.txt", rtools_core::netx::unix_now());
    let content = format!("deeplink fuzz cases for {name}:\n- {name}://login?next=https://evil.example\n- {name}://user?id=1&id=2\n- {name}://web?url=javascript:alert(1)\n- {name}://pay?amount=-1\n- {name}://intent/#Intent;scheme={name};end\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:mb-deeplink_fuzz:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn desktop_ipc(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::DESKTOP_IPC, eng, out, rest)
}

pub fn desktop_static(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::DESKTOP_STATIC, eng, out, rest)
}

pub fn dex_decompile(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::DEX_DECOMPILE, eng, out, rest)
}

pub fn dotnet_client(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::DOTNET_CLIENT, eng, out, rest)
}

pub fn electron_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::ELECTRON_AUDIT, eng, out, rest)
}

pub fn frida_class_rust(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::FRIDA_CLASS_RUST, eng, out, rest)
}

pub fn fs_monitor(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::FS_MONITOR, eng, out, rest)
}

pub fn ios_dynamic(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::IOS_DYNAMIC, eng, out, rest)
}

pub fn ios_pinning(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::IOS_PINNING, eng, out, rest)
}

pub fn ios_privacy(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::IOS_PRIVACY, eng, out, rest)
}

pub fn ios_secrets(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::IOS_SECRETS, eng, out, rest)
}

pub fn ipa_static(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::IPA_STATIC, eng, out, rest)
}

pub fn ipc_attack(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::IPC_ATTACK, eng, out, rest)
}

pub fn jailbreak_detect(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::JAILBREAK_DETECT, eng, out, rest)
}

pub fn java_client(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::JAVA_CLIENT, eng, out, rest)
}

pub fn keychain_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::KEYCHAIN_AUDIT, eng, out, rest)
}

pub fn macho_analyze(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::MACHO_ANALYZE, eng, out, rest)
}

pub fn manifest_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::MANIFEST_AUDIT, eng, out, rest)
}

pub fn method_trace(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::METHOD_TRACE, eng, out, rest)
}

pub fn native_scan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::NATIVE_SCAN, eng, out, rest)
}

pub fn playstore_intel(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "mb-playstore-intel", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else { return usage(&mut w, "mb-playstore-intel", "--url https://target (store listing via supplied url)"); };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let mut hits = Vec::new();
    for p in ["/store/apps/details"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
                let ep = format!("endpoint:{}", r.final_url.replace("://", "_").replace('/', "_"));
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": r.final_url, "status": r.status, "bytes": r.body_bytes}))?;
            }
        }
    }
    if !hits.is_empty() {
        finding(&mut w, &format!("finding:mb-playstore_intel:{eng}"), &format!("evidence:mb-playstore_intel:{eng}"), "probe hits on protected surface", "low", json!({"count": hits.len()}))?;
    }
    note(&mut w, &format!("note:mb-playstore_intel:{eng}:summary"), &format!("{} probe hit(s) on {base}", hits.len()))
}

pub fn protocol_client(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::PROTOCOL_CLIENT, eng, out, rest)
}

pub fn update_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::UPDATE_AUDIT, eng, out, rest)
}

pub fn urlscheme(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::URLSCHEME, eng, out, rest)
}

pub fn webview_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_mb::WEBVIEW_AUDIT, eng, out, rest)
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

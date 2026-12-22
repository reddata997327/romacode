//! Generated tools for CAT fx — real implementations over the rtools-core engines.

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

pub fn antiforensics_detect(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::ANTIFORENSICS_DETECT, eng, out, rest)
}

pub fn apfs_parse(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::APFS_PARSE, eng, out, rest)
}

pub fn auditd_hunt(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::AUDITD_HUNT, eng, out, rest)
}

pub fn auth_log_analyze(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::AUTH_LOG_ANALYZE, eng, out, rest)
}

pub fn browser_forensics(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::BROWSER_FORENSICS, eng, out, rest)
}

pub fn carve_files(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::CARVE_FILES, eng, out, rest)
}

pub fn cloudlog_hunt(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::CLOUDLOG_HUNT, eng, out, rest)
}

pub fn crash_analyze(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::CRASH_ANALYZE, eng, out, rest)
}

pub fn email_forensics(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::EMAIL_FORENSICS, eng, out, rest)
}

pub fn evtx_hunt(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::EVTX_HUNT, eng, out, rest)
}

pub fn ext_journal(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::EXT_JOURNAL, eng, out, rest)
}

pub fn fs_walk(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::FS_WALK, eng, out, rest)
}

pub fn image_mount(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::IMAGE_MOUNT, eng, out, rest)
}

pub fn linux_mem(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::LINUX_MEM, eng, out, rest)
}

pub fn lnk_jump(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::LNK_JUMP, eng, out, rest)
}

pub fn log_parse(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::LOG_PARSE, eng, out, rest)
}

pub fn mem_creds(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::MEM_CREDS, eng, out, rest)
}

pub fn mem_inject(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::MEM_INJECT, eng, out, rest)
}

pub fn mem_malware_hunt(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::MEM_MALWARE_HUNT, eng, out, rest)
}

pub fn mem_net(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::MEM_NET, eng, out, rest)
}

pub fn mem_parse(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::MEM_PARSE, eng, out, rest)
}

pub fn mft_parse(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::MFT_PARSE, eng, out, rest)
}

pub fn mobile_backup(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::MOBILE_BACKUP, eng, out, rest)
}

pub fn part_recover(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::PART_RECOVER, eng, out, rest)
}

pub fn registry_hive(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::REGISTRY_HIVE, eng, out, rest)
}

pub fn shadow_copy(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::SHADOW_COPY, eng, out, rest)
}

pub fn swap_hiber(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::SWAP_HIBER, eng, out, rest)
}

pub fn timeline(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::TIMELINE, eng, out, rest)
}

pub fn usb_history(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::USB_HISTORY, eng, out, rest)
}

pub fn weblog_attack(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_fx::WEBLOG_ATTACK, eng, out, rest)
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

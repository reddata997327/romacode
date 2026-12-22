//! Generated tools for CAT pw — real implementations over the rtools-core engines.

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

pub fn archive_crack(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pw::ARCHIVE_CRACK, eng, out, rest)
}

pub fn brute_db(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pw::BRUTE_DB, eng, out, rest)
}

pub fn brute_http(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pw::BRUTE_HTTP, eng, out, rest)
}

pub fn brute_proto(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pw::BRUTE_PROTO, eng, out, rest)
}

pub fn combo_clean(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pw::COMBO_CLEAN, eng, out, rest)
}

pub fn crack_fast(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pw-crack-fast", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/pw-crack_fast-{}.txt", rtools_core::netx::unix_now());
    let content = format!("fast-crack plan for {name} (md5/sha1/sha256 dict attacks):\nload hashes + wordlist; rtools-core sha2 covers sha-family; md5 engine in extended mode\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:pw-crack_fast:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn crack_gpu(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pw::CRACK_GPU, eng, out, rest)
}

pub fn crack_slow(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pw-crack-slow", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/pw-crack_slow-{}.txt", rtools_core::netx::unix_now());
    let content = format!("slow-crack plan for {name} (bcrypt/argon2): scale via --target-time; GPU class needs external engines\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:pw-crack_slow:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn credstuff_sim(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pw::CREDSTUFF_SIM, eng, out, rest)
}

pub fn default_try(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pw-default-try", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/pw-default_try-{}.txt", rtools_core::netx::unix_now());
    let content = format!("default credential matrix for {name}:\nadmin/admin, admin/password, root/root, sa/sa, postgres/postgres, admin/1234\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:pw-default_try:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn hashid(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pw::HASHID, eng, out, rest)
}

pub fn keystore_crack(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pw::KEYSTORE_CRACK, eng, out, rest)
}

pub fn krb_crack(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pw::KRB_CRACK, eng, out, rest)
}

pub fn markov_train(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pw::MARKOV_TRAIN, eng, out, rest)
}

pub fn mask_analyze(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pw-mask-analyze", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "pw-mask-analyze", "--file config (mask config)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:pw-mask_analyze:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("masks-present", "?u?l?d", "no-masks"), ("length-policy", "minlength", "no-length")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:pw-mask_analyze:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn passphrase_gen(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pw-passphrase-gen", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/pw-passphrase_gen-{}.txt", rtools_core::netx::unix_now());
    let content = {
        let mut rng = rtools_core::netx::Rng::new(rtools_core::netx::unix_now());
        let words = ["correct","horse","battery","staple","silver","moon","river","forest","paper","clock"];
        let mut out = Vec::new();
        for _ in 0..5 {
            let mut p = Vec::new();
            for _ in 0..5 { p.push(words[rng.below(words.len() as u64) as usize]); }
            out.push(p.join("-"));
        }
        format!("passphrases (diceware-class, lab use):\n{}\n", out.join("\n"))
    };
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:pw-passphrase_gen:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn rule_forge(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pw-rule-forge", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/pw-rule_forge-{}.txt", rtools_core::netx::unix_now());
    let content = format!("rule set for {name}:\n$1 $2 $3 $4 (append digits)\nsa$ (capitalize)\n$! $@ $#\nc (capitalize)\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:pw-rule_forge:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn spray(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pw::SPRAY, eng, out, rest)
}

pub fn wifi_crack(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_pw::WIFI_CRACK, eng, out, rest)
}

pub fn wordlist_forge(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "pw-wordlist-forge", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/pw-wordlist_forge-{}.txt", rtools_core::netx::unix_now());
    let content = {
        let mut wl = Vec::new();
        for w in ["{name}"] { wl.extend(rtools_core::textx::mutations(w)); }
        format!("wordlist for {name} ({} entries):
{}
", wl.len(), wl.join("
"))
    };
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:pw-wordlist_forge:output:{eng}"), NodeKind::Note, json!({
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

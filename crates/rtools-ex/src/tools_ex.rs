//! Generated tools for CAT ex — real implementations over the rtools-core engines.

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

pub fn aslr_brute(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ex::ASLR_BRUTE, eng, out, rest)
}

pub fn badchar_finder(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ex-badchar-finder", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ex-badchar_finder-{}.txt", rtools_core::netx::unix_now());
    let content = format!("badchar character set for {name}:\n{}\n", (0u8..=255).filter(|b| ![0x00,0x0a,0x0d,0x20].contains(b)).map(|b| format!("{:02x}", b)).collect::<Vec<_>>().join(" "));
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ex-badchar_finder:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn browser_fuzz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ex::BROWSER_FUZZ, eng, out, rest)
}

pub fn corpus_min(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ex::CORPUS_MIN, eng, out, rest)
}

pub fn crash_reduce(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ex::CRASH_REDUCE, eng, out, rest)
}

pub fn crash_triage(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ex::CRASH_TRIAGE, eng, out, rest)
}

pub fn cred_payload_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ex::CRED_PAYLOAD_LAB, eng, out, rest)
}

pub fn debug_engine(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ex::DEBUG_ENGINE, eng, out, rest)
}

pub fn deser_dotnet(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ex-deser-dotnet", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ex-deser_dotnet-{}.txt", rtools_core::netx::unix_now());
    let content = format!(".NET deser test plan for {name}: BinaryFormatter, TypeNameHandling.All — authorized lab\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ex-deser_dotnet:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn deser_java(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ex-deser-java", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ex-deser_java-{}.txt", rtools_core::netx::unix_now());
    let content = format!("java deser test plan for {name}: ysoserial-class gadget inventory (CommonsCollections1..7) — authorized lab\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ex-deser_java:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn deser_php(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ex-deser-php", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ex-deser_php-{}.txt", rtools_core::netx::unix_now());
    let content = format!("php unserial test plan for {name}: POP chain discovery, phar:// wrapper — authorized lab\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ex-deser_php:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn deser_python(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ex-deser-python", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ex-deser_python-{}.txt", rtools_core::netx::unix_now());
    let content = format!("python pickle test plan for {name}: __reduce__ RCE class — authorized lab\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ex-deser_python:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn deser_ruby_node(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ex-deser-ruby-node", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ex-deser_ruby_node-{}.txt", rtools_core::netx::unix_now());
    let content = format!("ruby/node deser test plan for {name}: Marshal, node-serialize — authorized lab\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ex-deser_ruby_node:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn dll_side_load_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ex::DLL_SIDE_LOAD_LAB, eng, out, rest)
}

pub fn fmtstr_kit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ex-fmtstr-kit", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ex-fmtstr_kit-{}.txt", rtools_core::netx::unix_now());
    let content = format!("format-string test payload set for {name}:\n%p %p %p %p\n%%9999s %n\n%99999999c%n\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ex-fmtstr_kit:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn fuzz_api(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ex::FUZZ_API, eng, out, rest)
}

pub fn fuzz_cmp(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ex::FUZZ_CMP, eng, out, rest)
}

pub fn fuzz_core(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ex-fuzz-core", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ex-fuzz_core-{}.txt", rtools_core::netx::unix_now());
    let content = format!("in-process fuzz plan for {name}: corpus dir + target cmd + crash dir; mutator: bitflip/arith/splice\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ex-fuzz_core:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn fuzz_farm(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ex-fuzz-farm", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ex-fuzz_farm-{}.txt", rtools_core::netx::unix_now());
    let content = format!("fuzz farm layout for {name}:\n- N workers, shared corpus, crash quarantine\n- targets: {name}\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ex-fuzz_farm:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn fuzz_file(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ex-fuzz-file", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ex-fuzz_file-{}.txt", rtools_core::netx::unix_now());
    let content = format!("file mutator plan for {name}: seed corpus, bitflip 1-4 bytes, boundary values 0x00/0xff/0x7f, length fuzz\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ex-fuzz_file:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn fuzz_harness(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ex-fuzz-harness", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ex-fuzz_harness-{}.txt", rtools_core::netx::unix_now());
    let content = format!("harness template for {name}:\nfn fuzz(input: &[u8]) {{ // feed target API\n}}\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ex-fuzz_harness:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn fuzz_net(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ex::FUZZ_NET, eng, out, rest)
}

pub fn heap_model(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ex::HEAP_MODEL, eng, out, rest)
}

pub fn hta_lnk_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ex-hta-lnk-lab", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ex-hta_lnk_lab-{}.txt", rtools_core::netx::unix_now());
    let content = format!("hta/lnk awareness lab plan for {name}: generate detection-test artifacts, review with AV/EDR, authorized use only\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ex-hta_lnk_lab:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn macro_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ex-macro-lab", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ex-macro_lab-{}.txt", rtools_core::netx::unix_now());
    let content = format!("macro detection-test document plan for {name} (authorized awareness sim):\n benign marker macro → triggers detection review only\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ex-macro_lab:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn mitigation_scan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ex::MITIGATION_SCAN, eng, out, rest)
}

pub fn nday_browser(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ex::NDAY_BROWSER, eng, out, rest)
}

pub fn pattern(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ex::PATTERN, eng, out, rest)
}

pub fn payload_obey(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ex-payload-obey", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ex-payload_obey-{}.txt", rtools_core::netx::unix_now());
    let content = format!("payload-obey plan for {name}: encode with charset constraints via ex-badchar-finder + ex-shellcode-enc\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ex-payload_obey:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn payloadgen(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ex-payloadgen", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ex-payloadgen-{}.txt", rtools_core::netx::unix_now());
    let content = format!("payload encoders for {name} (authorized lab):\n- XOR key 0x5a: {enc}\n- ROT13: {rot}\n- base64: {b64}\n- hex: {hex}\n- decoder stub: bytes.fromhex(\"{enc}\") then XOR 0x5a\n", enc = rtools_core::textx::hex_encode(&rtools_core::textx::xor_bytes(b"SHELLCODE-PLACEHOLDER", 0x5a)), rot = rtools_core::textx::rot13("SHELLCODE-PLACEHOLDER"), b64 = rtools_core::textx::b64_encode(b"SHELLCODE-PLACEHOLDER"), hex = rtools_core::textx::hex_encode(b"SHELLCODE-PLACEHOLDER"));
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ex-payloadgen:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn polyglot_file(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ex-polyglot-file", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ex-polyglot_file-{}.txt", rtools_core::netx::unix_now());
    let content = format!("polyglot construction plan for {name}: GIF+ZIP (GIF89a + PK\\x03\\x04 offset), PDF+ZIP — build in authorized lab\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ex-polyglot_file:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn pwn_template(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ex-pwn-template", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ex-pwn_template-{}.txt", rtools_core::netx::unix_now());
    let content = format!("pwn template for {name} (authorized lab):\n1. mitigation scan\n2. gadget harvest\n3. leak\n4. chain\n5. shell\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ex-pwn_template:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn rop_gadget(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ex::ROP_GADGET, eng, out, rest)
}

pub fn sandbox_escape_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ex::SANDBOX_ESCAPE_LAB, eng, out, rest)
}

pub fn sanitize_run(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ex::SANITIZE_RUN, eng, out, rest)
}

pub fn shellcode_enc(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ex-shellcode-enc", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ex-shellcode_enc-{}.txt", rtools_core::netx::unix_now());
    let content = format!("shellcode encoder bench for {name}:\nbadchars: 00,0a,0d,20\n- xor sweep: try keys 1..255 avoiding badchars\n- insert-nop alignment: 16\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ex-shellcode_enc:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn stager_http(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ex-stager-http", eng)?;
    let name = arg(rest, "name").unwrap_or_else(|| "target".into());
    let outdir = arg(rest, "out").unwrap_or_else(|| ".".into());
    let fname = format!("{outdir}/ex-stager_http-{}.txt", rtools_core::netx::unix_now());
    let content = format!("http stager config for {name}:\nGET /stage.bin HTTP/1.1\nHost: {name}\nUser-Agent: rtools\n\n(serving via rtools: python http.server on authorized lab)\n");
    let _ = std::fs::write(&fname, &content);
    emit_node(&mut w, &format!("note:ex-stager_http:output:{eng}"), NodeKind::Note, json!({
        "written_to": fname, "bytes": content.len(), "for": name,
        "policy": "authorized engagement artifact — review before any delivery",
    }))?;
    Ok(())
}

pub fn syscall_map(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ex::SYSCALL_MAP, eng, out, rest)
}

pub fn wasm_fuzz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ex::WASM_FUZZ, eng, out, rest)
}

pub fn xss_to_rce_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ex::XSS_TO_RCE_LAB, eng, out, rest)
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

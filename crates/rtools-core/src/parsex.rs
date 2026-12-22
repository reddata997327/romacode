//! parsex — format parsers used across categories: HTML tag stream, SQL tokens,
//! ZIP central directory, ELF/PE headers, pcap summary, protobuf varint decode,
//! YAML-lite checks. Pure std.

// ---------- HTML tag stream ----------

pub struct Tag {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub text: String,
}

/// Tokenize an HTML-ish document into tags with attribute key/values.
pub fn html_tags(body: &str) -> Vec<Tag> {
    let mut tags = Vec::new();
    let bytes: Vec<char> = body.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == '<' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_alphabetic() {
            let mut j = i + 1;
            let mut tag_str = String::new();
            while j < bytes.len() && bytes[j] != '>' {
                tag_str.push(bytes[j]);
                j += 1;
            }
            let name: String = tag_str.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_' || *c == ':' ).collect();
            let mut attrs = Vec::new();
            let rest = &tag_str[name.len()..];
            let mut k = 0;
            while k < rest.len() {
                // find name= value pairs
                while k < rest.len() && (rest.as_bytes()[k] == b' ' || rest.as_bytes()[k] == b'\n' || rest.as_bytes()[k] == b'\t') { k += 1; }
                let ns = k;
                while k < rest.len() && rest.as_bytes()[k] != b'=' && rest.as_bytes()[k] != b' ' { k += 1; }
                let aname = rest[ns..k].to_lowercase();
                if aname.is_empty() { k += 1; continue; }
                let mut aval = String::new();
                if k < rest.len() && rest.as_bytes()[k] == b'=' {
                    k += 1;
                    if k < rest.len() && (rest.as_bytes()[k] == b'"' || rest.as_bytes()[k] == b'\'') {
                        let q = rest.as_bytes()[k];
                        k += 1;
                        let vs = k;
                        while k < rest.len() && rest.as_bytes()[k] != q { k += 1; }
                        aval = rest[vs..k].to_string();
                        k += 1;
                    } else {
                        let vs = k;
                        while k < rest.len() && rest.as_bytes()[k] != b' ' { k += 1; }
                        aval = rest[vs..k].to_string();
                    }
                }
                attrs.push((aname, aval));
            }
            tags.push(Tag { name: name.to_lowercase(), attrs, text: String::new() });
            i = j + 1;
        } else if bytes[i] == '<' && i + 3 < bytes.len() && body[i..].starts_with("<!--") {
            let Some(e) = body[i..].find("-->") else { break };
            i += e + 3;
        } else {
            i += 1;
        }
    }
    tags
}

/// Visible text between tags (very light).
pub fn html_text(body: &str) -> String {
    let mut out = String::new();
    let mut depth = 0;
    let lower = body.to_lowercase();
    let mut skip_until: Option<&str> = None;
    for (i, line) in lower.split_inclusive('<').enumerate() { let _ = (i, line); }
    let _ = &mut skip_until;
    let mut idx = 0;
    while idx < body.len() {
        if let Some(p) = body[idx..].find('<') {
            out.push_str(&body[idx..idx + p]);
            let Some(e) = body[idx + p..].find('>') else { break };
            let tag = &body[idx + p..idx + p + e + 1].to_lowercase();
            if tag.starts_with("<script") || tag.starts_with("<style") {
                let close = tag.split_whitespace().next().unwrap_or("").trim_start_matches('<').trim_end_matches('>');
                if let Some(cpos) = body[idx + p + e..].find(&format!("</{close}>")) {
                    idx = idx + p + e + cpos + close.len() + 3;
                    continue;
                }
            }
            idx = idx + p + e + 1;
            depth += 1;
            let _ = depth;
        } else {
            out.push_str(&body[idx..]);
            break;
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

// ---------- SQL tokenizer ----------

#[derive(Debug, Clone, PartialEq)]
pub enum SqlTok {
    Keyword(String),
    Ident(String),
    Str(String),
    Num(String),
    Op(String),
    Comment(String),
}

pub fn sql_tokens(sql: &str) -> Vec<SqlTok> {
    let mut out = Vec::new();
    let kw = ["SELECT","FROM","WHERE","INSERT","INTO","VALUES","UPDATE","SET","DELETE","JOIN","LEFT","RIGHT","INNER","OUTER","ON","GROUP","BY","ORDER","LIMIT","OFFSET","UNION","ALL","CREATE","TABLE","DROP","ALTER","ADD","GRANT","REVOKE","AS","AND","OR","NOT","NULL","LIKE","IN","BETWEEN","HAVING","DISTINCT","CASE","WHEN","THEN","ELSE","END","EXEC","EXECUTE","CALL","MERGE","TRUNCATE","PRAGMA","BEGIN","COMMIT"];
    let mut chars = sql.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() { chars.next(); continue; }
        if c == '-' && chars.clone().nth(1) == Some('-') {
            let mut cm = String::new();
            while let Some(&c2) = chars.peek() {
                if c2 == '\n' { break; }
                cm.push(c2); chars.next();
            }
            out.push(SqlTok::Comment(cm));
        } else if c == '/' && chars.clone().nth(1) == Some('*') {
            let mut cm = String::from("/*");
            chars.next(); chars.next();
            let mut closed = false;
            while let Some(&c2) = chars.peek() {
                cm.push(c2); chars.next();
                if cm.ends_with("*/") { closed = true; break; }
            }
            let _ = closed;
            out.push(SqlTok::Comment(cm));
        } else if c == '\'' {
            chars.next();
            let mut s = String::new();
            while let Some(&c2) = chars.peek() {
                chars.next();
                if c2 == '\'' {
                    if chars.peek() == Some(&'\'') { s.push('\''); chars.next(); }
                    else { break; }
                } else { s.push(c2); }
            }
            out.push(SqlTok::Str(s));
        } else if c.is_ascii_digit() || (c == '-' && chars.clone().nth(1).map(|n| n.is_ascii_digit()).unwrap_or(false)) {
            let mut n = String::new();
            while let Some(&c2) = chars.peek() {
                if c2.is_ascii_digit() || c2 == '.' || c2 == 'x' || c2.is_ascii_hexdigit() && n == "0x" {
                    n.push(c2); chars.next();
                } else { break; }
            }
            out.push(SqlTok::Num(n));
        } else if c.is_alphabetic() || c == '_' {
            let mut w = String::new();
            while let Some(&c2) = chars.peek() {
                if c2.is_alphanumeric() || c2 == '_' || c2 == '$' { w.push(c2); chars.next(); }
                else { break; }
            }
            if kw.iter().any(|k| k.eq_ignore_ascii_case(&w)) {
                out.push(SqlTok::Keyword(w.to_uppercase()));
            } else {
                out.push(SqlTok::Ident(w));
            }
        } else {
            chars.next();
            out.push(SqlTok::Op(c.to_string()));
        }
    }
    out
}

pub fn sql_statements(tokens: &[SqlTok]) -> Vec<Vec<SqlTok>> {
    let mut out = Vec::new();
    let mut cur = Vec::new();
    for t in tokens {
        if matches!(t, SqlTok::Op(ref o) if o == ";") {
            if !cur.is_empty() { out.push(std::mem::take(&mut cur)); }
        } else {
            cur.push(t.clone());
        }
    }
    if !cur.is_empty() { out.push(cur); }
    out
}

// ---------- ZIP central directory ----------

pub struct ZipEntry {
    pub name: String,
    pub size: u64,
    pub compressed: u64,
    pub method: u16,
}

/// Parse ZIP End-of-Central-Directory + entries from raw bytes.
pub fn zip_entries(data: &[u8]) -> Option<Vec<ZipEntry>> {
    // find EOCD signature 0x06054b50 scanning backwards
    let mut eocd = None;
    let start = data.len().saturating_sub(66_000);
    let mut i = data.len();
    while i > start {
        if i >= 22 && data[i - 22..i - 18] == [0x50, 0x4b, 0x05, 0x06] {
            eocd = Some(i - 22);
            break;
        }
        i -= 1;
    }
    let e = eocd?;
    if e + 22 > data.len() { return None; }
    let count = u16::from_le_bytes([data[e + 10], data[e + 11]]) as usize;
    let cd_ofs = u32::from_le_bytes([data[e + 16], data[e + 17], data[e + 18], data[e + 19]]) as usize;
    let mut out = Vec::new();
    let mut p = cd_ofs;
    for _ in 0..count {
        if p + 46 > data.len() || data[p..p + 4] != [0x50, 0x4b, 0x01, 0x02] { break; }
        let method = u16::from_le_bytes([data[p + 10], data[p + 11]]);
        let csize = u32::from_le_bytes([data[p + 20], data[p + 21], data[p + 22], data[p + 23]]) as u64;
        let usize_ = u32::from_le_bytes([data[p + 24], data[p + 25], data[p + 26], data[p + 27]]) as u64;
        let nlen = u16::from_le_bytes([data[p + 28], data[p + 29]]) as usize;
        let elen = u16::from_le_bytes([data[p + 30], data[p + 31]]) as usize;
        let clen = u16::from_le_bytes([data[p + 32], data[p + 33]]) as usize;
        if p + 46 + nlen > data.len() { break; }
        let name = String::from_utf8_lossy(&data[p + 46..p + 46 + nlen]).into_owned();
        out.push(ZipEntry { name, size: usize_, compressed: csize, method });
        p += 46 + nlen + elen + clen;
    }
    Some(out)
}

/// List entries of an APK/JAR/ZIP file path.
pub fn zip_list_path(path: &str) -> Option<Vec<ZipEntry>> {
    let data = std::fs::read(path).ok()?;
    zip_entries(&data)
}

// ---------- ELF / PE ----------

pub fn elf_info(data: &[u8]) -> Option<serde_json::Value> {
    if data.len() < 64 || &data[0..4] != b"\x7fELF" { return None; }
    let class = if data[4] == 2 { "64-bit" } else { "32-bit" };
    let endian = if data[5] == 2 { "big" } else { "little" };
    let etype = u16::from_le_bytes([data[16], data[17]]);
    let machine = u16::from_le_bytes([data[18], data[19]]);
    let type_s = match etype { 1 => "relocatable", 2 => "executable", 3 => "shared", 4 => "core", _ => "unknown" };
    let mach_s = match machine { 3 => "x86", 62 => "x86-64", 40 => "arm", 183 => "aarch64", 8 => "mips", 20 => "ppc", 243 => "riscv", _ => "other" };
    // section header count
    let (shoff, shentsize, shnum) = if data[4] == 2 {
        let o = u64::from_le_bytes(data[0x28..0x30].try_into().ok()?) as usize;
        (o, u16::from_le_bytes([data[0x3a], data[0x3b]]) as usize, u16::from_le_bytes([data[0x3c], data[0x3d]]) as usize)
    } else {
        let o = u32::from_le_bytes(data[0x20..0x24].try_into().ok()?) as usize;
        (o, u16::from_le_bytes([data[0x2e], data[0x2f]]) as usize, u16::from_le_bytes([data[0x30], data[0x31]]) as usize)
    };
    let mut sections = Vec::new();
    if shoff > 0 && shentsize >= 40 {
        for i in 0..shnum.min(96) {
            let s = shoff + i * shentsize;
            if s + 40 > data.len() { break; }
            let size = if data[4] == 2 { u64::from_le_bytes(data[s + 32..s + 40].try_into().ok()?) } else { u32::from_le_bytes(data[s + 20..s + 24].try_into().ok()?) as u64 };
            let nameoff = u32::from_le_bytes(data[s..s + 4].try_into().ok()?) as usize;
            sections.push(serde_json::json!({"name_offset": nameoff, "size": size}));
        }
    }
    Some(serde_json::json!({"class": class, "endian": endian, "type": type_s, "machine": mach_s, "sections": sections.len()}))
}

pub fn pe_info(data: &[u8]) -> Option<serde_json::Value> {
    if data.len() < 64 || &data[0..2] != b"MZ" { return None; }
    let pe_off = u32::from_le_bytes(data[0x3c..0x40].try_into().ok()?) as usize;
    if pe_off + 24 > data.len() || &data[pe_off..pe_off + 4] != b"PE\x00\x00" { return None; }
    let machine = u16::from_le_bytes(data[pe_off + 4..pe_off + 6].try_into().ok()?);
    let nsec = u16::from_le_bytes(data[pe_off + 6..pe_off + 8].try_into().ok()?) as usize;
    let _opt_size = u16::from_le_bytes(data[pe_off + 20..pe_off + 22].try_into().ok()?) as usize;
    let mach_s = match machine { 0x8664 => "x86-64", 0x014c => "x86", 0x01c4 => "arm", 0xaa64 => "aarch64", _ => "other" };
    // timestamp
    let ts = u32::from_le_bytes(data[pe_off + 8..pe_off + 12].try_into().ok()?);
    Some(serde_json::json!({"machine": mach_s, "sections": nsec, "timestamp": crate::netx::iso_utc(ts as u64)}))
}

// ---------- pcap ----------

pub fn pcap_summary(data: &[u8]) -> Option<serde_json::Value> {
    if data.len() < 24 { return None; }
    let magic = u32::from_le_bytes(data[0..4].try_into().ok()?);
    let (le, nano) = match magic {
        0xa1b2c3d4 => (true, false),
        0xa1b23c4d => (true, true),
        0xd4c3b2a1 => (false, false),
        0x4d3cb2a1 => (false, true),
        _ => return None,
    };
    let rd16 = |b: &[u8]| if le { u16::from_le_bytes([b[0], b[1]]) } else { u16::from_be_bytes([b[0], b[1]]) };
    let rd32 = |b: &[u8]| if le { u32::from_le_bytes([b[0], b[1], b[2], b[3]]) } else { u32::from_be_bytes([b[0], b[1], b[2], b[3]]) };
    let linktype = rd32(&data[20..24]);
    let mut p = 24;
    let mut pkts = 0u64;
    let mut tcp = 0u64;
    let mut udp = 0u64;
    let mut ports = std::collections::BTreeMap::new();
    while p + 16 <= data.len() {
        let caplen = rd32(&data[p + 8..p + 12]) as usize;
        p += 16;
        if caplen > data.len().saturating_sub(p) || caplen > 65535 { break; }
        let pkt = &data[p..p + caplen];
        p += caplen;
        pkts += 1;
        // ethernet II
        if pkt.len() > 34 && pkt[12] == 0x08 && pkt[13] == 0x00 {
            let ihl = ((pkt[14] & 0x0f) * 4) as usize;
            let proto = pkt[23];
            let src_port;
            let dst_port;
            let l4 = 14 + ihl;
            if proto == 6 && pkt.len() >= l4 + 4 {
                tcp += 1;
                src_port = rd16(&pkt[l4..l4 + 2]);
                dst_port = rd16(&pkt[l4 + 2..l4 + 4]);
            } else if proto == 17 && pkt.len() >= l4 + 4 {
                udp += 1;
                src_port = rd16(&pkt[l4..l4 + 2]);
                dst_port = rd16(&pkt[l4 + 2..l4 + 4]);
            } else { continue; }
            *ports.entry(format!("{}->{}", src_port, dst_port)).or_insert(0u64) += 1;
        }
    }
    let top: Vec<(String, u64)> = ports.iter().map(|(k, v)| (k.clone(), *v)).collect();
    Some(serde_json::json!({"linktype": linktype, "nanosecond": nano, "packets": pkts, "tcp": tcp, "udp": udp, "top_flows": top.into_iter().take(20).collect::<Vec<_>>()}))
}

// ---------- protobuf varint raw decode (ap-protodecode) ----------

pub fn proto_decode_raw(data: &[u8], depth: u8) -> Vec<(u64, String, String)> {
    let mut out = Vec::new();
    let mut p = 0usize;
    while p < data.len() && depth < 6 {
        // field key varint
        let Some((key, np)) = varint(data, p) else { break };
        p = np;
        let field = key >> 3;
        let wire = key & 7;
        match wire {
            0 => { if let Some((v, np2)) = varint(data, p) { out.push((field, "varint".into(), v.to_string())); p = np2; } else { break } }
            1 => { if p + 8 <= data.len() { out.push((field, "fixed64".into(), crate::textx::hex_encode(&data[p..p + 8]))); p += 8; } else { break } }
            2 => {
                let Some((len, np2)) = varint(data, p) else { break };
                p = np2;
                let l = len as usize;
                if p + l > data.len() { break }
                let chunk = &data[p..p + l];
                let as_str = String::from_utf8_lossy(chunk);
                let printable = as_str.chars().all(|c| c.is_ascii_graphic() || c == ' ');
                if printable && l > 0 {
                    out.push((field, "string".into(), as_str.chars().take(80).collect()));
                } else if depth < 5 && !chunk.is_empty() {
                    let sub = proto_decode_raw(chunk, depth + 1);
                    if !sub.is_empty() {
                        out.push((field, "message".into(), serde_json::to_string(&sub).unwrap_or_default()));
                    } else {
                        out.push((field, "bytes".into(), crate::textx::hex_encode(&chunk[..l.min(32)])));
                    }
                } else {
                    out.push((field, "bytes".into(), crate::textx::hex_encode(&chunk[..l.min(32)])));
                }
                p += l;
            }
            5 => { if p + 4 <= data.len() { out.push((field, "fixed32".into(), crate::textx::hex_encode(&data[p..p + 4]))); p += 4; } else { break } }
            _ => break,
        }
    }
    out
}

fn varint(data: &[u8], pos: usize) -> Option<(u64, usize)> {
    let mut v = 0u64;
    let mut p = pos;
    for i in 0..10 {
        let b = *data.get(p)?;
        v |= ((b & 0x7f) as u64) << (i * 7);
        p += 1;
        if b & 0x80 == 0 { return Some((v, p)); }
    }
    None
}

// ---------- YAML-lite ----------

/// Detect yaml structural features (keys, anchors, multi-doc) — heuristic but real.
pub fn yaml_features(text: &str) -> serde_json::Value {
    let mut keys = Vec::new();
    let mut docs = 1;
    let mut anchors = 0;
    for line in text.lines() {
        let t = line.trim();
        if t == "---" { docs += 1; }
        if t.starts_with('&') || t.contains(": &") { anchors += 1; }
        if let Some(c) = t.find(':') {
            if c > 0 && !t.starts_with('#') {
                let k = t[..c].trim().to_string();
                if !k.is_empty() && keys.len() < 60 && !keys.contains(&k) { keys.push(k); }
            }
        }
    }
    serde_json::json!({"docs": docs, "anchors": anchors, "keys": keys})
}

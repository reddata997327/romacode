// Ported from `traffic/encoding.go` (71 Go LOC).
// Std/external deps: bytes, flate, gzip, zlib, io, http, strings, brotli
// STATUS: implemented - std-only gzip/zlib/deflate decoder (no external deps).

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, jbool, fnv64_hex, flowStateLock, replayNoncesLock, ftsQueueLock, paceLock, transparentRunningLock, transparentConnsLock, exchangeLock};

/// Content-Encoding value from an HTTP header object (case-insensitive key lookup).
fn contentEncoding(header: &serde_json::Value) -> String {
    if let Some(map) = header.as_object() {
        for (k, v) in map {
            if k.eq_ignore_ascii_case("Content-Encoding") {
                return v.as_str().unwrap_or("").trim().to_lowercase();
            }
            // Header maps may store multi-value lists.
            if k.eq_ignore_ascii_case("content-encoding") {
                if let Some(arr) = v.as_array() {
                    if let Some(first) = arr.first().and_then(|s| s.as_str()) {
                        return first.trim().to_lowercase();
                    }
                }
            }
        }
    }
    String::new()
}

/// `decodeBody` (traffic.go): decode a gzip/zlib/deflate/identity response body.
/// Returns { encoding, decoded, supported, len } — `decoded` is the lossy UTF-8 text of
/// the decompressed body when the encoding is supported, otherwise "".
pub fn decodeBody(_header: serde_json::Value, _body: Vec<u8>, _raw: Vec<u8>, _ok: bool) -> serde_json::Value {
    let enc = contentEncoding(&_header);
    let decoded_bytes: Option<Vec<u8>> = match enc.as_str() {
        "" | "identity" => Some(_body.clone()),
        "gzip" | "x-gzip" => gunzip(&_body).ok(),
        "deflate" => {
            // HTTP "deflate" means zlib-wrapped; fall back to raw deflate.
            zlib_inflate(&_body).or_else(|_e| inflate(&_body).map(|(d, _)| d)).ok()
        }
        "br" | "brotli" => None, // brotli needs a codec; std has none
        _ => None,
    };
    match decoded_bytes {
        Some(bytes) => {
            let text = String::from_utf8_lossy(&bytes).into_owned();
            serde_json::json!({"encoding": enc, "decoded": text, "supported": true, "len": bytes.len()})
        }
        None => {
            // Unsupported or corrupt encoding: expose the raw body lossily so the
            // capture UI still shows something useful.
            let text = String::from_utf8_lossy(&_body).into_owned();
            serde_json::json!({"encoding": enc, "decoded": text, "supported": false, "len": _body.len()})
        }
    }
}

/// `indexBody` (traffic.go): the FTS index payload — fnv64 of the decoded text.
pub fn indexBody(_header: serde_json::Value, _text: String, _ok: bool) -> serde_json::Value {
    serde_json::json!(fnv64_hex(_text.as_bytes()))
}

// ---- pure-std DEFLATE / gzip / zlib -----------------------------------------
//
// A minimal RFC 1950/1951/1952 decoder. Handles stored, fixed-Huffman and
// dynamic-Huffman blocks — everything Go's compress/gzip + compress/zlib cover
// for capture decoding. Returns (bytes, bits_consumed) for raw DEFLATE streams.

struct BitReader<'a> {
    data: &'a [u8],
    pos: usize, // byte position
    bit: u32,   // bit position within current byte (0..8)
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        BitReader { data, pos: 0, bit: 0 }
    }
    /// Read `n` bits LSB-first (RFC 1951 section 3.1.1).
    fn bits(&mut self, n: u32) -> Result<u32, &'static str> {
        let mut acc = 0u32;
        for i in 0..n {
            if self.pos >= self.data.len() {
                return Err("unexpected end of deflate stream");
            }
            let b = (self.data[self.pos] >> self.bit) & 1;
            acc |= (b as u32) << i;
            self.bit += 1;
            if self.bit == 8 {
                self.bit = 0;
                self.pos += 1;
            }
        }
        Ok(acc)
    }
    /// Align to the next byte boundary (used by stored blocks).
    fn align(&mut self) {
        if self.bit != 0 {
            self.bit = 0;
            self.pos += 1;
        }
    }
    /// Read raw bytes at a byte boundary.
    fn bytes(&mut self, n: usize) -> Result<&'a [u8], &'static str> {
        self.align();
        if self.pos + n > self.data.len() {
            return Err("unexpected end of deflate stream");
        }
        let out = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(out)
    }
}

/// A canonical Huffman decoder built from (lengths per symbol).
struct Huffman {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

impl Huffman {
    /// Build the decoding tables (RFC 1951 section 3.2.2).
    fn from_lengths(lengths: &[u8]) -> Huffman {
        let mut counts = [0u16; 16];
        for &l in lengths {
            counts[l as usize] += 1;
        }
        counts[0] = 0;
        let mut offs = [0u16; 16];
        for i in 1..16 {
            offs[i] = offs[i - 1] + counts[i - 1];
        }
        let mut symbols = vec![0u16; lengths.iter().filter(|&&l| l != 0).count()];
        for (sym, &l) in lengths.iter().enumerate() {
            if l != 0 {
                symbols[offs[l as usize] as usize] = sym as u16;
                offs[l as usize] += 1;
            }
        }
        Huffman { counts, symbols }
    }

    /// Decode one symbol, LSB-first canonical Huffman.
    fn decode(&self, br: &mut BitReader) -> Result<u16, &'static str> {
        let mut code = 0i32;
        let mut first = 0i32;
        let mut index = 0i32;
        for len in 1..16 {
            code |= br.bits(1)? as i32;
            let count = self.counts[len] as i32;
            if code - count < first {
                return Ok(self.symbols[(index + (code - first)) as usize]);
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        Err("invalid huffman code")
    }
}

const LENGTH_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LENGTH_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13,
];

/// Inflate a raw DEFLATE stream (RFC 1951) -> (output, next_byte_pos).
pub fn inflate(data: &[u8]) -> Result<(Vec<u8>, usize), &'static str> {
    let mut br = BitReader::new(data);
    let mut out: Vec<u8> = Vec::new();
    loop {
        let bfinal = br.bits(1)?;
        let btype = br.bits(2)?;
        match btype {
            0 => {
                // stored block: LEN (2 bytes), NLEN (2 bytes), then LEN raw bytes.
                br.align();
                let len_bytes = br.bytes(2)?;
                let len = (len_bytes[0] as usize) | ((len_bytes[1] as usize) << 8);
                let nlen_bytes = br.bytes(2)?;
                let nlen = (nlen_bytes[0] as usize) | ((nlen_bytes[1] as usize) << 8);
                if len != (!nlen & 0xFFFF) {
                    return Err("stored block LEN/NLEN mismatch");
                }
                let nbytes = br.bytes(len)?;
                out.extend_from_slice(nbytes);
            }
            1 => {
                // fixed Huffman
                let mut lit_lengths = [0u8; 288];
                for (i, l) in lit_lengths.iter_mut().enumerate() {
                    *l = if i < 144 { 8 } else if i < 256 { 9 } else if i < 280 { 7 } else { 8 };
                }
                let lit = Huffman::from_lengths(&lit_lengths);
                let dist_lengths = [5u8; 30];
                let dist = Huffman::from_lengths(&dist_lengths);
                inflate_block(&mut br, &lit, &dist, &mut out)?;
            }
            2 => {
                // dynamic Huffman
                let hlit = br.bits(5)? as usize + 257;
                let hdist = br.bits(5)? as usize + 1;
                let hclen = br.bits(4)? as usize + 4;
                const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
                let mut code_lengths = [0u8; 19];
                for i in 0..hclen {
                    code_lengths[ORDER[i]] = br.bits(3)? as u8;
                }
                let cl = Huffman::from_lengths(&code_lengths);
                let mut lengths = vec![0u8; hlit + hdist];
                let mut i = 0;
                while i < hlit + hdist {
                    let sym = cl.decode(&mut br)?;
                    match sym {
                        0..=15 => {
                            lengths[i] = sym as u8;
                            i += 1;
                        }
                        16 => {
                            if i == 0 {
                                return Err("length repeat with no previous");
                            }
                            let prev = lengths[i - 1];
                            let rep = 3 + br.bits(2)? as usize;
                            for _ in 0..rep {
                                if i >= lengths.len() {
                                    return Err("length repeat overflow");
                                }
                                lengths[i] = prev;
                                i += 1;
                            }
                        }
                        17 => {
                            let rep = 3 + br.bits(3)? as usize;
                            i += rep;
                        }
                        18 => {
                            let rep = 11 + br.bits(7)? as usize;
                            i += rep;
                        }
                        _ => return Err("invalid code length symbol"),
                    }
                }
                if i > hlit + hdist {
                    return Err("code length overflow");
                }
                let lit = Huffman::from_lengths(&lengths[..hlit]);
                let dist = Huffman::from_lengths(&lengths[hlit..]);
                inflate_block(&mut br, &lit, &dist, &mut out)?;
            }
            _ => return Err("invalid block type"),
        }
        if bfinal == 1 {
            break;
        }
        // Safety cap: 256 MiB of decompressed capture is plenty.
        if out.len() > 256 << 20 {
            return Err("decompressed body too large");
        }
    }
    Ok((out, br.pos))
}

/// Decode one Huffman block body into `out`.
fn inflate_block(br: &mut BitReader, lit: &Huffman, dist: &Huffman, out: &mut Vec<u8>) -> Result<(), &'static str> {
    loop {
        let sym = lit.decode(br)?;
        match sym {
            0..=255 => out.push(sym as u8),
            256 => return Ok(()),
            257..=285 => {
                let idx = (sym - 257) as usize;
                let len = LENGTH_BASE[idx] as usize + br.bits(LENGTH_EXTRA[idx] as u32)? as usize;
                let dsym = dist.decode(br)? as usize;
                if dsym >= 30 {
                    return Err("invalid distance symbol");
                }
                let d = DIST_BASE[dsym] as usize + br.bits(DIST_EXTRA[dsym] as u32)? as usize;
                if d == 0 || d > out.len() {
                    return Err("distance too far back");
                }
                let start = out.len() - d;
                for k in 0..len {
                    let b = out[start + k];
                    out.push(b);
                }
            }
            _ => return Err("invalid literal/length symbol"),
        }
        if out.len() > 256 << 20 {
            return Err("decompressed body too large");
        }
    }
}

/// CRC-32 (IEEE 802.3), used by gzip trailers.
fn crc32(data: &[u8]) -> u32 {
    static TABLE: std::sync::OnceLock<[u32; 256]> = std::sync::OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let mut t = [0u32; 256];
        for (i, e) in t.iter_mut().enumerate() {
            let mut c = i as u32;
            for _ in 0..8 {
                c = if c & 1 != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 };
            }
            *e = c;
        }
        t
    });
    let mut c = 0xFFFF_FFFFu32;
    for &b in data {
        c = table[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8);
    }
    c ^ 0xFFFF_FFFF
}

/// gunzip (RFC 1952): header + deflate + CRC32/ISIZE trailer.
pub fn gunzip(data: &[u8]) -> Result<Vec<u8>, &'static str> {
    if data.len() < 18 || data[0] != 0x1f || data[1] != 0x8b {
        return Err("not a gzip stream");
    }
    if data[2] != 8 {
        return Err("unsupported gzip compression method");
    }
    let flg = data[3];
    let mut pos = 10usize;
    if flg & 0x04 != 0 {
        // FEXTRA
        if pos + 2 > data.len() {
            return Err("truncated gzip extra");
        }
        let xlen = (data[pos] as usize) | ((data[pos + 1] as usize) << 8);
        pos += 2 + xlen;
    }
    if flg & 0x08 != 0 {
        // FNAME
        while pos < data.len() && data[pos] != 0 {
            pos += 1;
        }
        pos += 1;
    }
    if flg & 0x10 != 0 {
        // FCOMMENT
        while pos < data.len() && data[pos] != 0 {
            pos += 1;
        }
        pos += 1;
    }
    if flg & 0x02 != 0 {
        // FHCRC
        pos += 2;
    }
    if pos >= data.len() {
        return Err("truncated gzip stream");
    }
    let (out, next) = inflate(&data[pos..])?;
    let trailer = pos + next;
    if trailer + 8 > data.len() {
        return Err("missing gzip trailer");
    }
    let crc_stored = u32::from_le_bytes([data[trailer], data[trailer + 1], data[trailer + 2], data[trailer + 3]]);
    let isize_stored = u32::from_le_bytes([data[trailer + 4], data[trailer + 5], data[trailer + 6], data[trailer + 7]]);
    let crc_actual = crc32(&out);
    if crc_stored != crc_actual {
        return Err("gzip CRC mismatch");
    }
    if isize_stored != (out.len() as u32) {
        return Err("gzip ISIZE mismatch");
    }
    Ok(out)
}

/// zlib wrap (RFC 1950): CMF/FLG + deflate + Adler32.
pub fn zlib_inflate(data: &[u8]) -> Result<Vec<u8>, &'static str> {
    if data.len() < 6 {
        return Err("not a zlib stream");
    }
    let cmf = data[0];
    let flg = data[1];
    if cmf & 0x0F != 8 {
        return Err("unsupported zlib method");
    }
    if ((cmf as u32) * 256 + flg as u32) % 31 != 0 {
        return Err("bad zlib header check");
    }
    if flg & 0x20 != 0 {
        return Err("zlib preset dictionary not supported");
    }
    let (out, next) = inflate(&data[2..])?;
    let trailer = 2 + next;
    if trailer + 4 > data.len() {
        return Err("missing zlib trailer");
    }
    let stored = u32::from_be_bytes([data[trailer], data[trailer + 1], data[trailer + 2], data[trailer + 3]]);
    if stored != adler32(&out) {
        return Err("zlib Adler32 mismatch");
    }
    Ok(out)
}

/// Adler-32 checksum (RFC 1950).
pub fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65521;
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + byte as u32) % MOD;
        b = (b + a) % MOD;
    }
    (b << 16) | a
}

#[cfg(test)]
mod tests {
    use super::*;

    /// LSB-first bit writer (mirrors BitReader) with MSB-first Huffman code push.
    struct BitWriter {
        out: Vec<u8>,
        cur: u8,
        n: u32,
    }
    impl BitWriter {
        fn new() -> Self {
            BitWriter { out: Vec::new(), cur: 0, n: 0 }
        }
        fn push_bit(&mut self, b: u32) {
            self.cur |= ((b & 1) as u8) << self.n;
            self.n += 1;
            if self.n == 8 {
                self.out.push(self.cur);
                self.cur = 0;
                self.n = 0;
            }
        }
        /// Header/extra bits: LSB-first.
        fn push_lsb(&mut self, val: u32, n: u32) {
            for i in 0..n {
                self.push_bit((val >> i) & 1);
            }
        }
        /// Huffman codes: MSB-first (RFC 1951 3.1.1).
        fn push_code(&mut self, code: u32, n: u32) {
            for i in (0..n).rev() {
                self.push_bit((code >> i) & 1);
            }
        }
        fn finish(mut self) -> Vec<u8> {
            if self.n > 0 {
                self.out.push(self.cur);
            }
            self.out
        }
    }

    /// Fixed-Huffman literal (0-143: 8 bits, 0x30 + sym).
    fn push_lit(w: &mut BitWriter, sym: u8) {
        w.push_code(0x30 + sym as u32, 8);
    }

    /// A stored-block deflate stream containing "hello": BFINAL=1 BTYPE=00, LEN=5, NLEN=~5.
    #[test]
    fn inflate_stored_block() {
        let mut d = vec![0x01u8]; // BFINAL=1, BTYPE=00
        d.push(5);
        d.push(0);
        d.push(0xFA);
        d.push(0xFF); // NLEN = ~5 = 0xFFFA
        d.extend_from_slice(b"hello");
        let (out, _) = inflate(&d).unwrap();
        assert_eq!(out, b"hello");
    }

    #[test]
    fn roundtrip_identity_and_errors() {
        let v = serde_json::json!({"Content-Encoding": "gzip"});
        // Not-gzip body must be reported unsupported, not panic.
        let r = decodeBody(v, b"plain text".to_vec(), vec![], true);
        assert_eq!(r["encoding"], "gzip");
        assert_eq!(r["supported"], serde_json::json!(false));
        let v2 = serde_json::json!({"Content-Encoding": "identity"});
        let r2 = decodeBody(v2, b"plain text".to_vec(), vec![], true);
        assert_eq!(r2["decoded"], "plain text");
        assert_eq!(r2["supported"], serde_json::json!(true));
    }

    #[test]
    fn crc32_known_value() {
        // CRC32("123456789") = 0xCBF43926 (standard test vector).
        assert_eq!(crc32(b"123456789"), 0xCBF43926);
    }

    #[test]
    fn adler32_known_value() {
        // Adler32("Wikipedia") = 0x11E60398 (standard test vector).
        assert_eq!(adler32(b"Wikipedia"), 0x11E60398);
    }

    /// Fixed-Huffman block decoding literals ("hello") — exercises symbol tables.
    #[test]
    fn inflate_fixed_huffman_literals() {
        let mut w = BitWriter::new();
        w.push_lsb(1, 1); // BFINAL
        w.push_lsb(1, 2); // BTYPE=01 fixed
        for b in b"hello" {
            push_lit(&mut w, *b);
        }
        w.push_code(0, 7); // EOB (sym 256, 7-bit code 0)
        let d = w.finish();
        let (out, _) = inflate(&d).unwrap();
        assert_eq!(out, b"hello");
    }

    /// Fixed-Huffman with a length/distance back-reference: "aaaa" = 'a' + len4/dist1.
    #[test]
    fn inflate_fixed_huffman_with_backref() {
        let mut w = BitWriter::new();
        w.push_lsb(1, 1); // BFINAL
        w.push_lsb(1, 2); // BTYPE=01 fixed
        push_lit(&mut w, b'a'); // first 'a'
        // len 3 -> sym 257 (LENGTH_BASE[0]=3, 7-bit fixed code value sym-256=1):
        // 1 literal + 3-byte copy = "aaaa"
        w.push_code(1, 7);
        // dist 1 -> 5-bit distance code 0 (DIST_BASE[0]=1)
        w.push_code(0, 5);
        w.push_code(0, 7); // EOB
        let d = w.finish();
        let (out, _) = inflate(&d).unwrap();
        assert_eq!(out, b"aaaa");
    }
}

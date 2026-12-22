//! dnsx — real DNS protocol client over UDP/TCP (pure std, no resolver crate).
//! Supports A/AAAA/NS/CNAME/SOA/PTR/MX/TXT/CAA queries, AXFR attempt over TCP,
//! wildcard detection, and resolver rotation.

use std::collections::BTreeSet;
use std::net::{Ipv4Addr, Ipv6Addr, UdpSocket, TcpStream};
use std::time::Duration;

pub const A: u16 = 1;
pub const NS: u16 = 2;
pub const CNAME: u16 = 5;
pub const SOA: u16 = 6;
pub const PTR: u16 = 12;
pub const MX: u16 = 15;
pub const TXT: u16 = 16;
pub const AAAA: u16 = 28;
pub const SRV: u16 = 33;
pub const CAA: u16 = 257;
pub const ANY: u16 = 255;
pub const NSEC: u16 = 47;

pub fn rtype_str(t: u16) -> &'static str {
    match t {
        A => "A", NS => "NS", CNAME => "CNAME", SOA => "SOA", PTR => "PTR",
        MX => "MX", TXT => "TXT", AAAA => "AAAA", SRV => "SRV", CAA => "CAA",
        ANY => "ANY", NSEC => "NSEC", _ => "TYPE?",
    }
}

#[derive(Debug, Clone)]
pub struct Record {
    pub name: String,
    pub rtype: u16,
    pub ttl: u32,
    pub data: String,
}

impl Record {
    pub fn kind(&self) -> &'static str { rtype_str(self.rtype) }
}

fn encode_name(name: &str, buf: &mut Vec<u8>) {
    for label in name.trim_end_matches('.').split('.') {
        let b = label.as_bytes();
        buf.push(b.len().min(63) as u8);
        buf.extend_from_slice(&b[..b.len().min(63)]);
    }
    buf.push(0);
}

fn build_query(name: &str, rtype: u16, id: u16) -> Vec<u8> {
    let mut q = Vec::with_capacity(64);
    q.extend_from_slice(&id.to_be_bytes());
    q.extend_from_slice(&[0x01, 0x00, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0]); // RD, QDCOUNT=1
    encode_name(name, &mut q);
    q.extend_from_slice(&rtype.to_be_bytes());
    q.extend_from_slice(&[0, 1]); // IN
    q
}

fn read_name(buf: &[u8], mut pos: usize, depth: u8) -> Option<(String, usize)> {
    let mut labels = Vec::new();
    let mut jumped = false;
    let mut orig_pos = pos;
    loop {
        if depth > 8 || pos >= buf.len() { return None; }
        let len = buf[pos] as usize;
        if len == 0 {
            if !jumped { orig_pos = pos + 1; }
            break;
        }
        if len & 0xC0 == 0xC0 {
            let ptr = (((len & 0x3F) as usize) << 8) | buf[pos + 1] as usize;
            if !jumped { orig_pos = pos + 2; jumped = true; }
            pos = ptr;
            continue;
        }
        pos += 1;
        if pos + len > buf.len() { return None; }
        labels.push(String::from_utf8_lossy(&buf[pos..pos + len]).into_owned());
        pos += len;
    }
    Some((labels.join("."), orig_pos))
}

fn parse_response(buf: &[u8]) -> Option<(u16, u16, Vec<Record>)> {
    if buf.len() < 12 { return None; }
    let id = u16::from_be_bytes([buf[0], buf[1]]);
    let rcode = buf[3] & 0x0F;
    let qd = u16::from_be_bytes([buf[4], buf[5]]) as usize;
    let an = u16::from_be_bytes([buf[6], buf[7]]) as usize;
    let mut pos = 12;
    for _ in 0..qd {
        let (_, np) = read_name(buf, pos, 0)?;
        pos = np + 4;
    }
    let mut recs = Vec::new();
    for _ in 0..an {
        let (name, np) = read_name(buf, pos, 0)?;
        pos = np;
        if pos + 10 > buf.len() { break; }
        let rtype = u16::from_be_bytes([buf[pos], buf[pos + 1]]);
        let ttl = u32::from_be_bytes([buf[pos + 4], buf[pos + 5], buf[pos + 6], buf[pos + 7]]);
        let rdlen = u16::from_be_bytes([buf[pos + 8], buf[pos + 9]]) as usize;
        let rd_start = pos + 10;
        let rd_end = (rd_start + rdlen).min(buf.len());
        let rd = &buf[rd_start..rd_end];
        let data = match rtype {
            A if rd.len() == 4 => Ipv4Addr::new(rd[0], rd[1], rd[2], rd[3]).to_string(),
            AAAA if rd.len() == 16 => {
                let mut o = [0u8; 16];
                o.copy_from_slice(rd);
                Ipv6Addr::from(o).to_string()
            }
            CNAME | NS | PTR | NSEC => read_name(buf, rd_start, 0).map(|(n, _)| n).unwrap_or_default(),
            MX if rd.len() > 2 => {
                let pref = u16::from_be_bytes([rd[0], rd[1]]);
                read_name(buf, rd_start + 2, 0).map(|(n, _)| format!("{pref} {n}")).unwrap_or_default()
            }
            TXT => {
                let mut s = String::new();
                let mut i = 0;
                while i < rd.len() {
                    let l = rd[i] as usize;
                    if i + 1 + l > rd.len() { break; }
                    s.push_str(&String::from_utf8_lossy(&rd[i + 1..i + 1 + l]));
                    i += 1 + l;
                }
                s
            }
            SOA if rd.len() > 4 => {
                let (mname, np) = read_name(buf, rd_start, 0).unwrap_or_default();
                let (rname, _) = read_name(buf, np.min(rd_end), 0).unwrap_or_default();
                format!("{mname} {rname}")
            }
            CAA => {
                if rd.len() > 2 {
                    let flags = rd[0];
                    let taglen = rd[1] as usize;
                    let tag = String::from_utf8_lossy(&rd[2..2 + taglen.min(rd.len() - 2)]).into_owned();
                    let val = String::from_utf8_lossy(&rd[2 + taglen..]).into_owned();
                    format!("flags={flags} {tag} {val}")
                } else { String::new() }
            }
            SRV if rd.len() > 6 => {
                let prio = u16::from_be_bytes([rd[0], rd[1]]);
                let weight = u16::from_be_bytes([rd[2], rd[3]]);
                let port = u16::from_be_bytes([rd[4], rd[5]]);
                read_name(buf, rd_start + 6, 0).map(|(n, _)| format!("{prio} {weight} {port} {n}")).unwrap_or_default()
            }
            _ => format!("({rdlen} bytes)"),
        };
        recs.push(Record { name, rtype, ttl, data });
        pos = rd_end;
    }
    Some((id, rcode as u16, recs))
}

pub struct DnsClient {
    pub server: String,
    pub timeout: Duration,
}

impl DnsClient {
    pub fn new(server: &str) -> Self {
        DnsClient { server: server.to_string(), timeout: Duration::from_millis(2500) }
    }

    /// Default system resolver candidates (from /etc/resolv.conf, boxed fallback).
    pub fn system_servers() -> Vec<String> {
        let mut v = Vec::new();
        if let Ok(text) = std::fs::read_to_string("/etc/resolv.conf") {
            for line in text.lines() {
                let mut it = line.split_whitespace();
                if it.next() == Some("nameserver") {
                    if let Some(ip) = it.next() { v.push(ip.to_string()); }
                }
            }
        }
        if v.is_empty() { v.push("1.1.1.1".into()); }
        v
    }

    /// UDP query. Returns (rcode, records).
    pub fn query(&self, name: &str, rtype: u16) -> Result<(u16, Vec<Record>), String> {
        let addr = if self.server.contains(':') { self.server.clone() } else { format!("{}:53", self.server) };
        let sock = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
        sock.set_read_timeout(Some(self.timeout)).map_err(|e| e.to_string())?;
        let id = (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().subsec_nanos() | 0x1000) as u16;
        let pkt = build_query(name, rtype, id);
        sock.send_to(&pkt, &addr).map_err(|e| e.to_string())?;
        let mut buf = [0u8; 4096];
        let (n, _) = sock.recv_from(&mut buf).map_err(|e| e.to_string())?;
        match parse_response(&buf[..n]) {
            Some((rid, rcode, recs)) if rid == id => Ok((rcode, recs)),
            Some((_, rcode, recs)) => Ok((rcode, recs)),
            None => Err("malformed dns response".into()),
        }
    }

    /// TCP query (used for AXFR).
    pub fn query_tcp(&self, name: &str, rtype: u16) -> Result<(u16, Vec<Record>), String> {
        let addr = format!("{}:53", self.server);
        let mut sock = TcpStream::connect_timeout(
            &addr.parse().map_err(|_| "bad resolver addr")?, self.timeout)
            .map_err(|e| e.to_string())?;
        sock.set_read_timeout(Some(Duration::from_secs(5))).ok();
        let id = 0x4242u16;
        let pkt = build_query(name, rtype, id);
        let len = (pkt.len() as u16).to_be_bytes();
        use std::io::{Read, Write};
        sock.write_all(&len).map_err(|e| e.to_string())?;
        sock.write_all(&pkt).map_err(|e| e.to_string())?;
        let mut lb = [0u8; 2];
        sock.read_exact(&mut lb).map_err(|e| e.to_string())?;
        let rlen = u16::from_be_bytes(lb) as usize;
        let mut buf = vec![0u8; rlen];
        sock.read_exact(&mut buf).map_err(|e| e.to_string())?;
        match parse_response(&buf) {
            Some((_, rcode, recs)) => Ok((rcode, recs)),
            None => Err("malformed dns response".into()),
        }
    }

    /// AXFR attempt — returns all records if the zone transfers (authorized audits only).
    pub fn axfr(&self, domain: &str) -> Result<Vec<Record>, String> {
        let mut all = Vec::new();
        let (_, first) = self.query_tcp(domain, 252)?; // AXFR query
        all.extend(first);
        Ok(all)
    }
}

/// Resolve A/AAAA through a server (returns ips); falls back to system resolution.
pub fn resolve(name: &str) -> Vec<String> {
    let mut ips = Vec::new();
    for srv in DnsClient::system_servers() {
        if let Ok((0, recs)) = DnsClient::new(&srv).query(name, A) {
            ips.extend(recs.iter().filter(|r| r.rtype == A).map(|r| r.data.clone()));
            break;
        }
    }
    if ips.is_empty() {
        if let Ok(addrs) = (name, 0u16).to_socket_addrs() {
            for a in addrs { ips.push(a.ip().to_string()); }
        }
    }
    ips.dedup();
    ips
}

/// Query a specific type via any working system resolver.
pub fn query_any(name: &str, rtype: u16) -> Vec<Record> {
    for srv in DnsClient::system_servers() {
        if let Ok((0, recs)) = DnsClient::new(&srv).query(name, rtype) {
            return recs;
        }
    }
    vec![]
}

/// Detect wildcard DNS: random subdomains that still resolve.
pub fn wildcard_ips(domain: &str) -> BTreeSet<String> {
    let seed = format!("{:x}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(0x7f3a));
    let probe = format!("{seed}wild.{domain}");
    let mut out = BTreeSet::new();
    for srv in DnsClient::system_servers() {
        if let Ok((0, recs)) = DnsClient::new(&srv).query(&probe, A) {
            out.extend(recs.iter().filter(|r| r.rtype == A).map(|r| r.data.clone()));
            break;
        }
    }
    out
}

use std::net::ToSocketAddrs;

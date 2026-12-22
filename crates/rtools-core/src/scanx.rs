//! scanx — TCP connect scanning, banner grabbing, CIDR/host handling,
//! and a threaded worker pool.

use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// Parse "22,80,443,1000-2000" into a sorted deduped port list.
pub fn parse_ports(s: &str) -> Vec<u16> {
    let mut v = Vec::new();
    for part in s.split(',') {
        if let Some((a, b)) = part.split_once('-') {
            let a: u16 = a.trim().parse().unwrap_or(0);
            let b: u16 = b.trim().parse().unwrap_or(0);
            if (1..=65535).contains(&a) && a <= b {
                v.extend(a..=b);
            }
        } else if let Ok(p) = part.trim().parse::<u16>() {
            v.push(p);
        }
    }
    v.sort_unstable();
    v.dedup();
    v
}

/// Top ports by empirical frequency (nmap-ish ordering, curated).
pub const TOP_PORTS: &str = "80,443,22,21,23,25,53,135,139,445,1433,1521,3306,3389,5432,5900,6379,8080,8443,993,995,587,465,110,143,9200,27017,11211,2181,9092,5672,15672,2375,2376,5000,7001,4848,8181,8888,9000,9100,1900,5060,161,162,389,636,3268,88,464,135,5985,5986,1080,1194,1723,1812,4444,5555,6667,7777,32768,49152,10000,20000,25565";

/// Resolve one target (hostname, ip, or CIDR) to a list of IPs (capped).
pub fn expand_target(t: &str, cap: usize) -> Vec<IpAddr> {
    if let Some(cidr) = crate::netx::iter_cidr(t, cap).first().map(|_| ()) {
        let _ = cidr;
        return crate::netx::iter_cidr(t, cap);
    }
    if let Ok(ip) = t.parse::<IpAddr>() {
        return vec![ip];
    }
    let mut out = Vec::new();
    if let Ok(addrs) = (t, 0u16).to_socket_addrs() {
        for a in addrs { out.push(a.ip()); }
        out.dedup();
    }
    out
}

#[derive(Clone)]
pub struct ScanResult {
    pub ip: IpAddr,
    pub port: u16,
    pub open: bool,
}

/// Parallel TCP connect scan over resolved targets × ports.
pub fn connect_scan(ips: &[IpAddr], ports: &[u16], concurrency: usize, timeout_ms: u64) -> Vec<ScanResult> {
    let mut work: Vec<(IpAddr, u16)> = Vec::with_capacity(ips.len() * ports.len());
    for &ip in ips {
        for &p in ports { work.push((ip, p)); }
    }
    let queue = Arc::new(Mutex::new(work));
    let results: Arc<Mutex<Vec<ScanResult>>> = Arc::new(Mutex::new(Vec::new()));
    let workers = concurrency.clamp(1, 1024);
    let timeout = Duration::from_millis(timeout_ms.max(50));
    thread::scope(|s| {
        for _ in 0..workers {
            let (q, r) = (Arc::clone(&queue), Arc::clone(&results));
            s.spawn(move || loop {
                let item = { q.lock().unwrap().pop() };
                let Some((ip, port)) = item else { break };
                let open = TcpStream::connect_timeout(&SocketAddr::new(ip, port), timeout).is_ok();
                r.lock().unwrap().push(ScanResult { ip, port, open });
            });
        }
    });
    let out = results.lock().unwrap();
    let mut v = out.clone();
    v.sort_by_key(|r| (r.ip, r.port));
    v
}

/// Grab a service banner: connect, optionally send a probe, read what comes back.
pub fn banner_grab(ip: IpAddr, port: u16, timeout_ms: u64) -> Option<String> {
    let addr = SocketAddr::new(ip, port);
    let mut sock = TcpStream::connect_timeout(&addr, Duration::from_millis(timeout_ms.max(100))).ok()?;
    sock.set_read_timeout(Some(Duration::from_millis(1200))).ok();
    sock.set_write_timeout(Some(Duration::from_millis(1200))).ok();
    // protocol-aware probes for services that wait for the client to speak
    let probe: Option<Vec<u8>> = match port {
        80 | 8080 | 8000 | 8888 | 5000 => Some(b"HEAD / HTTP/1.1\r\nHost: probe\r\nConnection: close\r\n\r\n".to_vec()),
        25 | 587 | 465 => None,      // SMTP: server speaks first
        21 | 110 | 143 | 993 | 995 => None,
        1433 => Some(vec![0x12, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x15, 0x00, 0x00, 0x00]), // MSSQL prelogin-ish
        443 | 8443 => Some(crate::tlsx::client_hello_bytes(443)),
        _ => Some(b"\r\n".to_vec()), // generic newline nudge
    };
    if let Some(p) = probe {
        let _ = sock.write_all(&p);
    }
    let mut buf = vec![0u8; 1024];
    let n = sock.read(&mut buf).unwrap_or(0);
    if n == 0 { return None; }
    buf.truncate(n);
    let printable: String = buf.iter().map(|&b| if (0x20..0x7e).contains(&b) || b == b'\n' || b == b'\r' || b == b'\t' {
        b as char
    } else if b == 0 {
        '.'
    } else {
        '.'
    }).collect();
    let s = printable.trim().to_string();
    if s.is_empty() { None } else { Some(s.chars().take(300).collect()) }
}

/// Well-known service guess by port number.
pub fn port_service(port: u16) -> &'static str {
    match port {
        21 => "ftp", 22 => "ssh", 23 => "telnet", 25 => "smtp", 53 => "dns",
        80 => "http", 110 => "pop3", 135 => "msrpc", 139 => "netbios-ssn",
        143 => "imap", 161 => "snmp", 389 => "ldap", 443 => "https", 445 => "smb",
        465 => "smtps", 587 => "smtp-submission", 636 => "ldaps", 993 => "imaps",
        995 => "pop3s", 1080 => "socks", 1433 => "mssql", 1521 => "oracle",
        1723 => "pptp", 1812 => "radius", 1883 => "mqtt", 2181 => "zookeeper",
        2375 => "docker", 2376 => "docker-tls", 3306 => "mysql", 3389 => "rdp",
        5000 => "http-alt", 5060 => "sip", 5432 => "postgresql", 5555 => "adb",
        5672 => "amqp", 5900 => "vnc", 5985 => "winrm", 6379 => "redis",
        6667 => "irc", 7777 => "game", 8080 => "http-proxy", 8443 => "https-alt",
        8888 => "http-alt", 9000 => "sonar/http", 9092 => "kafka", 9100 => "printer",
        9200 => "elasticsearch", 11211 => "memcached", 15672 => "rabbitmq-mgmt",
        27017 => "mongodb", 49152 => "msrpc-dyn", 6443 => "k8s-api", 10250 => "kubelet",
        _ => "unknown",
    }
}

/// ICMP-free liveness: TCP-ping a few high-signal ports.
pub fn tcp_alive(ip: IpAddr, timeout_ms: u64) -> bool {
    for port in [80, 443, 22, 445, 3389, 8080] {
        if TcpStream::connect_timeout(&SocketAddr::new(ip, port), Duration::from_millis(timeout_ms.max(100))).is_ok() {
            return true;
        }
    }
    false
}

/// Dedup helper.
pub fn dedup(vs: Vec<String>) -> Vec<String> {
    let s: BTreeSet<String> = vs.into_iter().collect();
    s.into_iter().collect()
}

//! ns-connectscan — real parallel TCP connect scan (no root needed).

use crate::{open_out, VERSION};
use clap::Args;
use rtools_core::{emit_edge, emit_meta, emit_node, endpoint_id, host_id, EdgeKind, NodeKind};
use serde_json::json;
use std::io;
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Args)]
pub struct ConnectscanArgs {
    #[arg(long, required = true)]
    pub eng: String,
    #[arg(long = "target", required = true, num_args = 1..)]
    pub targets: Vec<String>,
    /// Comma list and/or ranges, e.g. "22,80,443,1000-2000".
    #[arg(
        long,
        default_value = "21,22,23,25,53,80,110,135,139,143,443,445,465,587,993,995,1433,1521,3306,3389,5432,5900,6379,8080,8443,9200"
    )]
    pub ports: String,
    #[arg(long, default_value_t = 64)]
    pub concurrency: usize,
    #[arg(long, default_value_t = 1500)]
    pub timeout_ms: u64,
    #[arg(short = 'o', long)]
    pub out: Option<String>,
}

fn parse_ports(s: &str) -> Vec<u16> {
    let mut v: Vec<u16> = Vec::new();
    for part in s.split(',') {
        if let Some((a, b)) = part.split_once('-') {
            let a: u16 = a.trim().parse().unwrap_or(0);
            let b: u16 = b.trim().parse().unwrap_or(0);
            if (1..=65535).contains(&a) && a <= b {
                for p in a..=b {
                    v.push(p);
                }
            }
        } else if let Ok(p) = part.trim().parse::<u16>() {
            v.push(p);
        }
    }
    v.sort_unstable();
    v.dedup();
    v
}

pub fn run(a: ConnectscanArgs) -> io::Result<()> {
    let ports = parse_ports(&a.ports);
    let mut w = open_out(&a.out)?;
    let timeout = Duration::from_millis(a.timeout_ms);
    emit_meta(&mut w, "ns-connectscan", VERSION, &a.eng)?;

    for raw in &a.targets {
        let host = raw.trim();
        let ips: Vec<IpAddr> = (host, 0u16)
            .to_socket_addrs()
            .map(|i| i.map(|s| s.ip()).collect())
            .unwrap_or_default();
        if ips.is_empty() {
            emit_node(
                &mut w,
                &format!("note:{host}:no-resolve"),
                NodeKind::Note,
                json!({ "note": "no DNS resolution", "host": host }),
            );
            continue;
        }
        emit_node(&mut w, &host_id(host), NodeKind::Host, json!({ "name": host }));

        // work queue: (ip, port) for every resolved ip × port
        let work: Vec<(IpAddr, u16)> = ips
            .iter()
            .flat_map(|&ip| ports.iter().map(move |&p| (ip, p)))
            .collect();
        let queue = Arc::new(Mutex::new(work));
        let results: Arc<Mutex<Vec<(IpAddr, u16, bool)>>> = Arc::new(Mutex::new(Vec::new()));
        let workers = a.concurrency.clamp(1, 512);

        thread::scope(|s| {
            for _ in 0..workers {
                let (queue, results) = (Arc::clone(&queue), Arc::clone(&results));
                s.spawn(move || loop {
                    let item = { queue.lock().unwrap().pop() };
                    let Some((ip, port)) = item else { break; };
                    let addr = SocketAddr::new(ip, port);
                    let open = TcpStream::connect_timeout(&addr, timeout).is_ok();
                    results.lock().unwrap().push((ip, port, open));
                });
            }
        });

        let mut results = Arc::try_unwrap(results)
            .ok()
            .expect("results arc unique after scope")
            .into_inner()
            .unwrap();
        results.sort_by_key(|r| (r.0, r.1));
        let mut emitted = std::collections::BTreeSet::new();
        let mut open_count = 0usize;
        for (ip, port, open) in results {
            if !open {
                continue;
            }
            open_count += 1;
            let id = endpoint_id(&ip.to_string(), port);
            if emitted.insert(id.clone()) {
                emit_node(
                    &mut w,
                    &id,
                    NodeKind::Endpoint,
                    json!({ "addr": ip.to_string(), "port": port, "proto": "tcp" }),
                );
                emit_edge(
                    &mut w,
                    &host_id(host),
                    &id,
                    EdgeKind::HasEndpoint,
                    json!({}),
                );
            }
        }
        emit_node(
            &mut w,
            &format!("note:connectscan:{host}:summary"),
            NodeKind::Note,
            json!({ "note": format!("{open_count} open tcp endpoint(s)"), "host": host }),
        );
    }
    Ok(())
}

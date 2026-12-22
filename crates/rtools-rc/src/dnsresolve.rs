//! rc-dnsresolve — real DNS A/AAAA resolution via the system resolver.

use rtools_core::util::open_out;
use crate::VERSION;
use clap::Args;
use rtools_core::{emit_edge, emit_meta, emit_node, host_id, ip_id, EdgeKind, NodeKind};
use serde_json::json;
use std::io;
use std::net::ToSocketAddrs;

#[derive(Args)]
pub struct DnsresolveArgs {
    /// Engagement id (required by every rtools tool).
    #[arg(long, required = true)]
    pub eng: String,
    /// One or more hostnames to resolve.
    #[arg(long = "target", required = true, num_args = 1..)]
    pub targets: Vec<String>,
    /// Output JSONL file (`-` = stdout, default).
    #[arg(short = 'o', long)]
    pub out: Option<String>,
}

pub fn run(a: DnsresolveArgs) -> io::Result<()> {
    let mut w = open_out(&a.out)?;
    emit_meta(&mut w, "rc-dnsresolve", VERSION, &a.eng)?;
    for raw in &a.targets {
        let host = raw.trim();
        emit_node(&mut w, &host_id(host), NodeKind::Host, json!({ "name": host }))?;
        match (host, 0u16).to_socket_addrs() {
            Ok(addrs) => {
                let mut seen = std::collections::BTreeSet::new();
                for sa in addrs {
                    let ip = sa.ip().to_string();
                    if !seen.insert(ip.clone()) {
                        continue;
                    }
                    let id = ip_id(&ip);
                    emit_node(&mut w, &id, NodeKind::Ip, json!({ "addr": ip }))?;
                    emit_edge(
                        &mut w,
                        &host_id(host),
                        &id,
                        EdgeKind::ResolvesTo,
                        json!({}),
                    )?;
                }
                if seen.is_empty() {
                    emit_node(
                        &mut w,
                        &format!("note:{host}:no-records"),
                        NodeKind::Note,
                        json!({ "note": "no A/AAAA records" }),
                    )?;
                }
            }
            Err(e) => {
                emit_node(
                    &mut w,
                    &format!("note:{host}:error"),
                    NodeKind::Note,
                    json!({ "note": format!("resolve failed: {e}") }),
                )?;
            }
        }
    }
    Ok(())
}

//! rc-ctsearch — Certificate Transparency subdomain discovery via crt.sh.
//!
//! Queries `https://crt.sh/?q=%.<domain>&output=json`, collects unique
//! certificate names, and emits host + cert nodes with `resolves_to`-style
//! `exposes` edges (the CT log exposes the host name).

use rtools_core::util::open_out;
use crate::VERSION;
use clap::Args;
use rtools_core::{emit_edge, emit_meta, emit_node, host_id, EdgeKind, NodeKind};
use serde_json::json;
use std::io;
use std::collections::BTreeSet;

#[derive(Args)]
pub struct CtsearchArgs {
    #[arg(long, required = true)]
    pub eng: String,
    /// Domain to search (e.g. example.com).
    #[arg(long, required = true)]
    pub domain: String,
    #[arg(short = 'o', long)]
    pub out: Option<String>,
}

#[derive(serde::Deserialize)]
struct CtRecord {
    name_value: String,
    // other fields (issuer, not_before, ...) ignored
}

pub fn run(a: CtsearchArgs) -> io::Result<()> {
    let mut w = open_out(&a.out)?;
    emit_meta(&mut w, "rc-ctsearch", VERSION, &a.eng)?;

    let url = format!("https://crt.sh/?q=%25.{}&output=json", a.domain);
    let resp = match ureq::get(&url).set("User-Agent", "rtools/rc-ctsearch").call() {
        Ok(r) => r,
        Err(e) => {
            emit_node(
                &mut w,
                &format!("note:ctsearch:{}:error", a.domain),
                NodeKind::Note,
                json!({ "note": format!("crt.sh request failed: {e}"), "url": url }),
            )?;
            return Ok(());
        }
    };
    let records: Vec<CtRecord> = match resp.into_json() {
        Ok(r) => r,
        Err(e) => {
            emit_node(
                &mut w,
                &format!("note:ctsearch:{}:parse-error", a.domain),
                NodeKind::Note,
                json!({ "note": format!("crt.sh parse failed: {e}") }),
            )?;
            return Ok(());
        }
    };

    // cert node representing the CT log query result set
    let cert_id = format!("cert:ct:{}:{}", a.domain, records.len());
    emit_node(
        &mut w,
        &cert_id,
        NodeKind::Cert,
        json!({ "source": "crt.sh", "domain": a.domain, "record_count": records.len() }),
    )?;

    let mut hosts: BTreeSet<String> = BTreeSet::new();
    for rec in &records {
        for name in rec.name_value.split(|c| c == '\n' || c == ',') {
            let n = name.trim().trim_start_matches('*').trim_start_matches('.').to_lowercase();
            if n.is_empty() || n == a.domain.to_lowercase() {
                continue;
            }
            hosts.insert(n);
        }
    }
    for h in &hosts {
        let id = host_id(h);
        emit_node(&mut w, &id, NodeKind::Host, json!({ "name": h, "source": "crt.sh" }))?;
        emit_edge(&mut w, &cert_id, &id, EdgeKind::Exposes, json!({}))?;
    }
    emit_node(
        &mut w,
        &format!("note:ctsearch:{}:summary", a.domain),
        NodeKind::Note,
        json!({ "note": format!("discovered {} unique subdomain(s) via CT", hosts.len()) }),
    )?;
    Ok(())
}

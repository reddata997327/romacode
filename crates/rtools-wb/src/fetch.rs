//! wb-fetch — real HTTP GET + link extraction.

use crate::{open_out, VERSION};
use clap::Args;
use rtools_core::{emit_edge, emit_meta, emit_node, host_id, EdgeKind, NodeKind};
use serde_json::json;
use std::collections::BTreeSet;
use std::io::{self, Read};

#[derive(Args)]
pub struct FetchArgs {
    #[arg(long, required = true)]
    pub eng: String,
    #[arg(long, required = true)]
    pub url: String,
    #[arg(long, default_value_t = 1_048_576)]
    pub max_bytes: usize,
    #[arg(short = 'o', long)]
    pub out: Option<String>,
}

pub fn run(a: FetchArgs) -> io::Result<()> {
    let mut w = open_out(&a.out)?;
    emit_meta(&mut w, "wb-fetch", VERSION, &a.eng)?;

    let host = a
        .url
        .split('/')
        .nth(2)
        .unwrap_or("")
        .split('@')
        .last()
        .unwrap_or("")
        .to_string();

    let resp = match ureq::get(&a.url).set("User-Agent", "rtools/wb-fetch").call() {
        Ok(r) => r,
        Err(e) => {
            emit_node(
                &mut w,
                "note:fetch:error",
                NodeKind::Note,
                json!({ "note": format!("fetch failed: {e}"), "url": a.url }),
            );
            return Ok(());
        }
    };
    let status = resp.status();
    let ctype = resp.header("Content-Type").unwrap_or("").to_string();
    let mut body = String::new();
    let _ = resp.into_reader().take(a.max_bytes as u64).read_to_string(&mut body);

    emit_node(&mut w, &host_id(&host), NodeKind::Host, json!({ "name": host }));
    let ep_id = format!("endpoint:{host}:0");
    emit_node(
        &mut w,
        &ep_id,
        NodeKind::Endpoint,
        json!({ "url": a.url, "host": host, "status": status, "content_type": ctype, "body_bytes": body.len() }),
    );
    emit_edge(&mut w, &host_id(&host), &ep_id, EdgeKind::HasEndpoint, json!({}));

    // crude link extraction (no HTML parser dep): href="..." and src="..."
    let mut links: BTreeSet<String> = BTreeSet::new();
    for tag in body.split("href=\"").skip(1) {
        if let Some(end) = tag.find('"') {
            let href = &tag[..end];
            if href.starts_with("http") || href.starts_with('/') {
                links.insert(href.to_string());
            }
        }
    }
    for (i, link) in links.iter().take(500).enumerate() {
        let id = format!("endpoint:link:{i}");
        emit_node(&mut w, &id, NodeKind::Endpoint, json!({ "href": link }));
    }
    emit_node(
        &mut w,
        "note:fetch:summary",
        NodeKind::Note,
        json!({ "note": format!("{} unique link(s) extracted", links.len()) }),
    );
    Ok(())
}

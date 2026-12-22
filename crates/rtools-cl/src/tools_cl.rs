//! Generated tools for CAT cl — real implementations over the rtools-core engines.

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

pub fn artifact_integrity(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cl-artifact-integrity", eng)?;
    let Some(file) = arg(rest, "file") else { return usage(&mut w, "cl-artifact-integrity", "--file config (release manifest)"); };
    let Ok(text) = std::fs::read_to_string(&file) else { return note(&mut w, &format!("note:cl-artifact_integrity:error"), &format!("cannot read {file}")); };
    let lower = text.to_lowercase();
    let mut checks = serde_json::Map::new();
    for (key, good, bad) in [("sha-sums", "sha256", "no-checksums"), ("signatures", "sigstore", "unsigned")] {
        let state = if lower.contains(&good.to_lowercase()) { "good" } else if lower.contains(&bad.to_lowercase()) { "BAD" } else { "absent" };
        checks.insert(key.to_string(), json!(state));
    }
    jn(&mut w, &format!("note:cl-artifact_integrity:{eng}"), json!({"file": file, "checks": checks}))?;
    Ok(())
}

pub fn aws_cost_abuse(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::AWS_COST_ABUSE, eng, out, rest)
}

pub fn aws_enum(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::AWS_ENUM, eng, out, rest)
}

pub fn aws_exposure(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cl-aws-exposure", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else { return usage(&mut w, "cl-aws-exposure", "--url https://target (public exposure of supplied bucket/url)"); };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let mut hits = Vec::new();
    for p in ["/", "?list-type=2&max-keys=10"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
                let ep = format!("endpoint:{}", r.final_url.replace("://", "_").replace('/', "_"));
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": r.final_url, "status": r.status, "bytes": r.body_bytes}))?;
            }
        }
    }
    if !hits.is_empty() {
        finding(&mut w, &format!("finding:cl-aws_exposure:{eng}"), &format!("evidence:cl-aws_exposure:{eng}"), "probe hits on protected surface", "low", json!({"count": hits.len()}))?;
    }
    note(&mut w, &format!("note:cl-aws_exposure:{eng}:summary"), &format!("{} probe hit(s) on {base}", hits.len()))
}

pub fn azure_apps(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::AZURE_APPS, eng, out, rest)
}

pub fn azure_enum(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::AZURE_ENUM, eng, out, rest)
}

pub fn azure_exposure(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cl-azure-exposure", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else { return usage(&mut w, "cl-azure-exposure", "--url https://target (storage exposure)"); };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let mut hits = Vec::new();
    for p in ["/", "?comp=list"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
                let ep = format!("endpoint:{}", r.final_url.replace("://", "_").replace('/', "_"));
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": r.final_url, "status": r.status, "bytes": r.body_bytes}))?;
            }
        }
    }
    if !hits.is_empty() {
        finding(&mut w, &format!("finding:cl-azure_exposure:{eng}"), &format!("evidence:cl-azure_exposure:{eng}"), "probe hits on protected surface", "low", json!({"count": hits.len()}))?;
    }
    note(&mut w, &format!("note:cl-azure_exposure:{eng}:summary"), &format!("{} probe hit(s) on {base}", hits.len()))
}

pub fn azure_rbac(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::AZURE_RBAC, eng, out, rest)
}

pub fn cfn_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::CFN_AUDIT, eng, out, rest)
}

pub fn cicd_enum(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cl-cicd-enum", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else { return usage(&mut w, "cl-cicd-enum", "--url https://target (jenkins/gitlab surface)"); };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let mut hits = Vec::new();
    for p in ["/job/", "/api/v4/projects", "/pipeline", "/jenkins/api/json"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
                let ep = format!("endpoint:{}", r.final_url.replace("://", "_").replace('/', "_"));
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": r.final_url, "status": r.status, "bytes": r.body_bytes}))?;
            }
        }
    }
    if !hits.is_empty() {
        finding(&mut w, &format!("finding:cl-cicd_enum:{eng}"), &format!("evidence:cl-cicd_enum:{eng}"), "probe hits on protected surface", "low", json!({"count": hits.len()}))?;
    }
    note(&mut w, &format!("note:cl-cicd_enum:{eng}:summary"), &format!("{} probe hit(s) on {base}", hits.len()))
}

pub fn cloudsql_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cl-cloudsql-audit", eng)?;
    let targets: Vec<String> = arg_multi(rest, "target").into_iter().flat_map(|t| t.split(',').map(String::from).collect::<Vec<_>>()).collect();
    if targets.is_empty() { return usage(&mut w, "cl-cloudsql-audit", "--target host (CloudSQL surface)"); }
    let mut found = Vec::new();
    for t in &targets {
        let ips = rtools_core::scanx::expand_target(t, 8);
        for ip in &ips {
            for p in [3306, 5432] {
                if let Some(b) = rtools_core::scanx::banner_grab(*ip, p, 1200) {
                    found.push(json!({"ip": ip.to_string(), "port": p, "banner_head": b.chars().take(140).collect::<String>(), "service": rtools_core::scanx::port_service(p)}));
                    let ep = format!("endpoint:{}:{}", ip, p);
                    emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"addr": ip.to_string(), "port": p, "banner_head": b.chars().take(140).collect::<String>()}))?;
                }
            }
        }
    }
    if !found.is_empty() {
        finding(&mut w, &format!("finding:cl-cloudsql_audit:{eng}"), &format!("evidence:cl-cloudsql_audit:{eng}"), "exposed services identified", "low", json!({"count": found.len()}))?;
    }
    note(&mut w, &format!("note:cl-cloudsql_audit:{eng}:summary"), &format!("{} banner(s) captured", found.len()))
}

pub fn cloudtrail_gap(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::CLOUDTRAIL_GAP, eng, out, rest)
}

pub fn dep_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::DEP_AUDIT, eng, out, rest)
}

pub fn dockerfile_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::DOCKERFILE_AUDIT, eng, out, rest)
}

pub fn ec2_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::EC2_AUDIT, eng, out, rest)
}

pub fn entra_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::ENTRA_AUDIT, eng, out, rest)
}

pub fn escape_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::ESCAPE_LAB, eng, out, rest)
}

pub fn etcd_check(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cl-etcd-check", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else { return usage(&mut w, "cl-etcd-check", "--url https://target (etcd 2379)"); };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let mut hits = Vec::new();
    for p in ["/version", "/health"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
                let ep = format!("endpoint:{}", r.final_url.replace("://", "_").replace('/', "_"));
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": r.final_url, "status": r.status, "bytes": r.body_bytes}))?;
            }
        }
    }
    if !hits.is_empty() {
        finding(&mut w, &format!("finding:cl-etcd_check:{eng}"), &format!("evidence:cl-etcd_check:{eng}"), "probe hits on protected surface", "low", json!({"count": hits.len()}))?;
    }
    note(&mut w, &format!("note:cl-etcd_check:{eng}:summary"), &format!("{} probe hit(s) on {base}", hits.len()))
}

pub fn exposed_api(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cl-exposed-api", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else { return usage(&mut w, "cl-exposed-api", "--url https://target (exposed kube API)"); };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let mut hits = Vec::new();
    for p in ["/api/v1/namespaces", "/version", "/healthz"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
                let ep = format!("endpoint:{}", r.final_url.replace("://", "_").replace('/', "_"));
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": r.final_url, "status": r.status, "bytes": r.body_bytes}))?;
            }
        }
    }
    if !hits.is_empty() {
        finding(&mut w, &format!("finding:cl-exposed_api:{eng}"), &format!("evidence:cl-exposed_api:{eng}"), "probe hits on protected surface", "low", json!({"count": hits.len()}))?;
    }
    note(&mut w, &format!("note:cl-exposed_api:{eng}:summary"), &format!("{} probe hit(s) on {base}", hits.len()))
}

pub fn gce_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::GCE_AUDIT, eng, out, rest)
}

pub fn gcp_enum(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::GCP_ENUM, eng, out, rest)
}

pub fn gcp_iam(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::GCP_IAM, eng, out, rest)
}

pub fn gcp_secrets(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::GCP_SECRETS, eng, out, rest)
}

pub fn gcs_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cl-gcs-audit", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else { return usage(&mut w, "cl-gcs-audit", "--url https://target (GCS bucket anon list)"); };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let mut hits = Vec::new();
    for p in ["/", "?max-keys=10"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
                let ep = format!("endpoint:{}", r.final_url.replace("://", "_").replace('/', "_"));
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": r.final_url, "status": r.status, "bytes": r.body_bytes}))?;
            }
        }
    }
    if !hits.is_empty() {
        finding(&mut w, &format!("finding:cl-gcs_audit:{eng}"), &format!("evidence:cl-gcs_audit:{eng}"), "probe hits on protected surface", "low", json!({"count": hits.len()}))?;
    }
    note(&mut w, &format!("note:cl-gcs_audit:{eng}:summary"), &format!("{} probe hit(s) on {base}", hits.len()))
}

pub fn gke_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::GKE_AUDIT, eng, out, rest)
}

pub fn iam_path(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::IAM_PATH, eng, out, rest)
}

pub fn image_vuln(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::IMAGE_VULN, eng, out, rest)
}

pub fn k8s_bench(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::K8S_BENCH, eng, out, rest)
}

pub fn k8s_enum(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cl-k8s-enum", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else { return usage(&mut w, "cl-k8s-enum", "--url https://target (kube API anonymous)"); };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let mut hits = Vec::new();
    for p in ["/version", "/api/v1/namespaces", "/api/v1/pods"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
                let ep = format!("endpoint:{}", r.final_url.replace("://", "_").replace('/', "_"));
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": r.final_url, "status": r.status, "bytes": r.body_bytes}))?;
            }
        }
    }
    if !hits.is_empty() {
        finding(&mut w, &format!("finding:cl-k8s_enum:{eng}"), &format!("evidence:cl-k8s_enum:{eng}"), "probe hits on protected surface", "low", json!({"count": hits.len()}))?;
    }
    note(&mut w, &format!("note:cl-k8s_enum:{eng}:summary"), &format!("{} probe hit(s) on {base}", hits.len()))
}

pub fn k8s_manifest(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::K8S_MANIFEST, eng, out, rest)
}

pub fn lambda_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::LAMBDA_AUDIT, eng, out, rest)
}

pub fn managed_id(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::MANAGED_ID, eng, out, rest)
}

pub fn metadata_reach(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cl-metadata-reach", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else { return usage(&mut w, "cl-metadata-reach", "--url https://target (169.254.169.254 via SSRF/instance context)"); };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let mut hits = Vec::new();
    for p in ["/latest/meta-data/", "/latest/api/token"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
                let ep = format!("endpoint:{}", r.final_url.replace("://", "_").replace('/', "_"));
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": r.final_url, "status": r.status, "bytes": r.body_bytes}))?;
            }
        }
    }
    if !hits.is_empty() {
        finding(&mut w, &format!("finding:cl-metadata_reach:{eng}"), &format!("evidence:cl-metadata_reach:{eng}"), "probe hits on protected surface", "low", json!({"count": hits.len()}))?;
    }
    note(&mut w, &format!("note:cl-metadata_reach:{eng}:summary"), &format!("{} probe hit(s) on {base}", hits.len()))
}

pub fn mfa_report(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::MFA_REPORT, eng, out, rest)
}

pub fn pipeline_poison(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::PIPELINE_POISON, eng, out, rest)
}

pub fn policy_engine(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::POLICY_ENGINE, eng, out, rest)
}

pub fn rbac_abuse(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::RBAC_ABUSE, eng, out, rest)
}

pub fn registry_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cl-registry-audit", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else { return usage(&mut w, "cl-registry-audit", "--url https://target (docker registry v2)"); };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let mut hits = Vec::new();
    for p in ["/v2/_catalog", "/v2/"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
                let ep = format!("endpoint:{}", r.final_url.replace("://", "_").replace('/', "_"));
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": r.final_url, "status": r.status, "bytes": r.body_bytes}))?;
            }
        }
    }
    if !hits.is_empty() {
        finding(&mut w, &format!("finding:cl-registry_audit:{eng}"), &format!("evidence:cl-registry_audit:{eng}"), "probe hits on protected surface", "low", json!({"count": hits.len()}))?;
    }
    note(&mut w, &format!("note:cl-registry_audit:{eng}:summary"), &format!("{} probe hit(s) on {base}", hits.len()))
}

pub fn runtime_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::RUNTIME_AUDIT, eng, out, rest)
}

pub fn s3_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cl-s3-audit", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else { return usage(&mut w, "cl-s3-audit", "--url https://target (bucket ACL read via anonymous GET; supply bucket URL)"); };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let mut hits = Vec::new();
    for p in ["/", "?list-type=2"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
                let ep = format!("endpoint:{}", r.final_url.replace("://", "_").replace('/', "_"));
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": r.final_url, "status": r.status, "bytes": r.body_bytes}))?;
            }
        }
    }
    if !hits.is_empty() {
        finding(&mut w, &format!("finding:cl-s3_audit:{eng}"), &format!("evidence:cl-s3_audit:{eng}"), "probe hits on protected surface", "low", json!({"count": hits.len()}))?;
    }
    note(&mut w, &format!("note:cl-s3_audit:{eng}:summary"), &format!("{} probe hit(s) on {base}", hits.len()))
}

pub fn secret_scan_ci(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::SECRET_SCAN_CI, eng, out, rest)
}

pub fn secrets_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::SECRETS_AUDIT, eng, out, rest)
}

pub fn storage_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "cl-storage-audit", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else { return usage(&mut w, "cl-storage-audit", "--url https://target (azure blob container list)"); };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let mut hits = Vec::new();
    for p in ["/", "?restype=container&comp=list"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
                let ep = format!("endpoint:{}", r.final_url.replace("://", "_").replace('/', "_"));
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": r.final_url, "status": r.status, "bytes": r.body_bytes}))?;
            }
        }
    }
    if !hits.is_empty() {
        finding(&mut w, &format!("finding:cl-storage_audit:{eng}"), &format!("evidence:cl-storage_audit:{eng}"), "probe hits on protected surface", "low", json!({"count": hits.len()}))?;
    }
    note(&mut w, &format!("note:cl-storage_audit:{eng}:summary"), &format!("{} probe hit(s) on {base}", hits.len()))
}

pub fn supply_sig(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::SUPPLY_SIG, eng, out, rest)
}

pub fn tf_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_cl::TF_AUDIT, eng, out, rest)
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

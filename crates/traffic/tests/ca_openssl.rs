// Integration check: the generated CA and leaf must be valid X.509 as judged
// by openssl (not just by this crate's own parser). Skips quietly when openssl
// is not installed.

use std::process::Command;

fn openssl_ok() -> bool {
    Command::new("openssl").arg("version").output().map(|o| o.status.success()).unwrap_or(false)
}

#[test]
fn generated_certs_parse_and_verify_with_openssl() {
    if !openssl_ok() { eprintln!("openssl not installed; skipping"); return; }
    let tmp = std::env::temp_dir().join(format!("roma-ca-openssl-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    std::env::set_var("ROMA_CA_DIR", &tmp);

    // Root CA on disk.
    let root = romacode_traffic::ca::mitmCA::GetRootCA();
    assert_eq!(root["exists"], serde_json::json!(true));
    let cert_name = romacode_traffic::ca::caCertName;
    let cert_path = format!("{}/{cert_name}", tmp.display());

    // Leaf for a DNS host and an IP host.
    let leaf = romacode_traffic::ca::mitmCA::GetCert(serde_json::json!({"host": "example.test"}));
    let leaf_cert = leaf["cert"].as_str().unwrap().to_string();
    let leaf_ip = romacode_traffic::ca::mitmCA::GetCert(serde_json::json!({"host": "127.0.0.1"}));
    let leaf_ip_cert = leaf_ip["cert"].as_str().unwrap().to_string();

    // 1. openssl parses every certificate.
    for p in [&cert_path, &leaf_cert, &leaf_ip_cert] {
        let out = Command::new("openssl").args(["x509", "-in", p, "-noout", "-text"]).output().expect("run openssl");
        let ok = out.status.success();
        let err = String::from_utf8_lossy(&out.stderr).to_string();
        assert!(ok, "openssl rejected {p}: {err}");
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        assert!(text.contains("ecdsa-with-SHA256") || text.contains("ECDSA-SHA256"), "expected ECDSA-SHA256 signature algorithm in {p}");
        assert!(text.contains("P-256") || text.contains("prime256v1"), "expected P-256 key in {p}");
    }

    // 2. SANs present: DNS on the leaf, IP on the loopback leaf, CA:TRUE on the root.
    let root_out = Command::new("openssl").args(["x509", "-in", &cert_path, "-noout", "-text"]).output().unwrap();
    let root_text = String::from_utf8_lossy(&root_out.stdout).to_string();
    assert!(root_text.contains("CA:TRUE"), "root must be a CA");
    let leaf_out = Command::new("openssl").args(["x509", "-in", &leaf_cert, "-noout", "-text"]).output().unwrap();
    let leaf_text = String::from_utf8_lossy(&leaf_out.stdout).to_string();
    assert!(leaf_text.contains("DNS:example.test"), "leaf SAN must carry the DNS name");
    let ip_out = Command::new("openssl").args(["x509", "-in", &leaf_ip_cert, "-noout", "-text"]).output().unwrap();
    let ip_text = String::from_utf8_lossy(&ip_out.stdout).to_string();
    assert!(ip_text.contains("IP Address:127.0.0.1"), "leaf SAN must carry the IP");

    // 3. openssl verifies the leaf against the root as a CA chain.
    let out = Command::new("openssl").args(["verify", "-CAfile", &cert_path, &leaf_cert]).output().expect("run openssl verify");
    let ok = out.status.success();
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(ok, "openssl verify failed: {stdout} {stderr}");
    assert!(stdout.contains("OK"), "openssl verify must print OK");

    let _ = std::fs::remove_dir_all(&tmp);
    std::env::remove_var("ROMA_CA_DIR");
}
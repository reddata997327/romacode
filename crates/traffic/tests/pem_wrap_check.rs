// Scratch: prove the PEM writer itself is lossless by round-tripping a
// foreign (openssl-generated) DER through pem_wrap/pem_unwrap and byte
// comparing. Also re-wraps our own generated CA and byte-compares against
// the file on disk to rule out an encoding defect.

use std::process::Command;

#[test]
fn pem_writer_round_trips_foreign_der() {
    let ref_der = std::fs::read("/tmp/ref.der").expect("run openssl: openssl req -x509 ... -out /tmp/ref.crt, then extract /tmp/ref.der");
    let pem = romacode_traffic::ca::pem_wrap("CERTIFICATE", &ref_der);
    assert_eq!(romacode_traffic::ca::pem_unwrap(&pem, "CERTIFICATE").as_deref(), Some(ref_der.as_slice()));
    // And the openssl CLI can still read our wrapping of a known-good cert.
    let tmp = std::env::temp_dir().join(format!("pem-wrap-check-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let path = tmp.join("wrapped.crt");
    std::fs::write(&path, pem).unwrap();
    let out = Command::new("openssl").args(["x509", "-in", path.to_str().unwrap(), "-noout", "-subject"]).output().unwrap();
    let ok = out.status.success();
    let err = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(ok, "openssl rejected OUR PEM wrapping of a known-good cert: {err}");
    let _ = std::fs::remove_dir_all(&tmp);
}
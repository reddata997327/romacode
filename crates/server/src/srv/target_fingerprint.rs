//! Target fingerprint (Roma: server/target_fingerprint.rs): a stable
//! identity for a target (scheme + host + port + path prefix), so runs can
//! recognize the same target across sessions.

pub fn fingerprint(url: &str) -> String {
    let lower = url.to_lowercase();
    let digest = romacode_server::agent::finding_fingerprint::fnv1a_64(lower.as_bytes());
    format!("tgt-{:016x}", digest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprints_are_stable() {
        assert_eq!(fingerprint("https://Example.com/x"), fingerprint("https://example.com/x"));
    }
}

//! Finding fingerprint: normalized class+name identity of a finding, so
//! duplicates collapse before they reach the findings registry. Std-only
//! FNV-1a instead of sha2 (the roma server carries no dependencies).

/// Fingerprint: normalized class+name, 16 hex chars.
pub fn fingerprint(vulnclass: &str, name: &str) -> String {
    let norm = format!(
        "{}|{}",
        vulnclass.trim().to_lowercase(),
        name.trim().to_lowercase()
    );
    format!("{:016x}", fnv1a_64(norm.as_bytes()))
}

/// FNV-1a 64-bit (the same normalization order the Roma port uses).
pub fn fnv1a_64(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprints_are_normalized() {
        assert_eq!(fingerprint("XSS", "login"), fingerprint("xss ", " login"));
        assert_ne!(fingerprint("xss", "login"), fingerprint("sqli", "login"));
        assert_eq!(fnv1a_64(b""), 0xcbf29ce484222325);
    }
}

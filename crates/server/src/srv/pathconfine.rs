//! Path confinement (Roma: server/pathconfine.rs): the shared resolver the
//! engine file endpoints use — everything under the work dir; escapes
//! land on the root.

pub fn resolve(root: &std::path::Path, rel: &str) -> std::path::PathBuf {
    let mut out = root.to_path_buf();
    for comp in std::path::Path::new(rel).components() {
        if let std::path::Component::Normal(seg) = comp {
            out.push(seg);
        }
    }
    out
}

pub fn is_under(root: &std::path::Path, path: &std::path::Path) -> bool {
    path.starts_with(root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confinement() {
        let root = std::path::Path::new("/tmp/root");
        assert!(is_under(root, &resolve(root, "a/b.txt")));
        assert_eq!(resolve(root, "../../x"), root.join("x"));
    }
}

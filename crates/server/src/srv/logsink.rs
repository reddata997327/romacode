//! Log sink (Roma: server/logsink.rs): mirror engine log lines to a file
//! under the state dir (append-only JSONL).

pub fn mirror_to_file(path: &std::path::Path, limit_recent: usize) -> usize {
    let lines = super::logs::LogCapture::shared().history(limit_recent);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut n = 0;
    use std::io::Write as _;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        for line in lines {
            let doc = romacode_server::json::o(vec![
                ("id", romacode_server::json::n(line.id as f64)),
                ("ts", romacode_server::json::s(&line.ts)),
                ("level", romacode_server::json::s(&line.level)),
                ("msg", romacode_server::json::s(&line.msg)),
            ]);
            let _ = writeln!(f, "{}", romacode_server::json::to_string(&doc));
            n += 1;
        }
    }
    n
}

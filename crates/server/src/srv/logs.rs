//! LogCapture: in-memory ring of engine log lines (Roma: server/logs.go).

use std::sync::Mutex;

#[derive(Debug, Clone)]
pub struct LogLine {
    pub id: u64,
    pub ts: String,
    pub level: String,
    pub msg: String,
}

pub struct LogCapture {
    inner: Mutex<Vec<LogLine>>,
    next_id: Mutex<u64>,
    max: usize,
}

impl LogCapture {
    pub fn new(max: usize) -> Self {
        LogCapture {
            inner: Mutex::new(Vec::with_capacity(256)),
            next_id: Mutex::new(1),
            max,
        }
    }

    /// The process-wide sink the engine layer logs to.
    pub fn shared() -> &'static LogCapture {
        static SINK: std::sync::OnceLock<LogCapture> = std::sync::OnceLock::new();
        SINK.get_or_init(|| LogCapture::new(2000))
    }

    /// Log appends one line.
    pub fn log(&self, level: &str, msg: &str) {
        let mut next = self.next_id.lock().unwrap();
        let id = *next;
        *next += 1;
        drop(next);
        let line = LogLine {
            id,
            ts: super::util::now_iso(),
            level: level.into(),
            msg: msg.into(),
        };
        let mut v = self.inner.lock().unwrap();
        v.push(line);
        if v.len() > self.max {
            let cut = v.len() - self.max;
            v.drain(0..cut);
        }
    }

    pub fn info(&self, msg: &str) {
        self.log("info", msg);
    }
    pub fn warn(&self, msg: &str) {
        self.log("warn", msg);
    }
    pub fn error(&self, msg: &str) {
        self.log("error", msg);
    }

    /// History returns the last `limit` lines ascending.
    pub fn history(&self, limit: usize) -> Vec<LogLine> {
        let v = self.inner.lock().unwrap();
        let start = v.len().saturating_sub(limit);
        v[start..].to_vec()
    }

    pub fn len(&self) -> usize {
        self.inner.lock().unwrap().len()
    }
}

impl Default for LogCapture {
    fn default() -> Self {
        Self::new(2000)
    }
}

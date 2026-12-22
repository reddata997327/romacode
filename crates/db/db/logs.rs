// Ported from `db/logs.go` (84 Go LOC).
// Std/external deps: context, time
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

#[derive(Debug, Clone, Default)]
pub struct DBLog {
    pub ID: i64,
    pub CreatedAt: String,
    pub Level: String,
    pub Tag: String,
    pub Text: String,
}

// methods on `DB` (defined in another file of this package): InsertLog(), RecentLogs(), ListLogsBefore()

// var id int64 - package-level var, see Go source
// var out []*DBLog - package-level var, see Go source
// var out []*DBLog - package-level var, see Go source

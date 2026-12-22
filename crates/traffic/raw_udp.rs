// Ported from `traffic/raw_udp.go` (211 Go LOC).
// Std/external deps: sql, fmt, strings, time
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

#[derive(Debug, Clone, Default)]
pub struct RawUDPDatagram {
    pub ID: String,
    pub AssociationID: String,
    pub Protocol: String,
    pub Host: String,
    pub Port: i64,
    pub Direction: serde_json::Value,
    pub Timestamp: serde_json::Value,
    pub Size: i64,
    pub Preview: Vec<u8>,
    pub Blob: String,
}

#[derive(Debug, Clone, Default)]
pub struct RawUDPFilter {
    pub AssociationID: String,
    pub Host: String,
    pub Port: i64,
    pub Direction: String,
    pub Limit: i64,
    pub Offset: i64,
}

// methods on `Traffic` (defined in another file of this package): newRawUDPDatagramID(), RecordRawUDPDatagram(), GetRawUDPDatagram(), ListRawUDPDatagrams(), CountRawUDPDatagrams()

// var d RawUDPDatagram - package-level var, see Go source
// var blob sql.NullString - package-level var, see Go source
// var conds []string - package-level var, see Go source
// var args []any - package-level var, see Go source
// var total int - package-level var, see Go source
// var d RawUDPDatagram - package-level var, see Go source
// var blob sql.NullString - package-level var, see Go source
// var conds []string - package-level var, see Go source
// var args []any - package-level var, see Go source
// var n int - package-level var, see Go source

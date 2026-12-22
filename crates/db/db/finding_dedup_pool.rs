// Ported from `db/finding_dedup_pool.go` (124 Go LOC).
// Std/external deps: json, strings
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

#[derive(Debug, Clone, Default)]
pub struct FindingDedupMeta {
    pub AssetIDs: Vec<i64>,
    pub Status: String,
}

// methods on `ExplorationStore` (defined in another file of this package): FindingsSharingAssets(), FindingDedupMetadata()

// const prefixedNodeCols = `n.id, n.kind, n.payload, n.priority, n.state, ` + // non-literal, see Go source
// var out []*Node - package-level var, see Go source
// var n Node - package-level var, see Go source
// var payload []byte - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var rawAssets []byte - package-level var, see Go source
// var status string - package-level var, see Go source
// var aids []int64 - package-level var, see Go source

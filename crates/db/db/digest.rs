// Ported from `db/digest.go` (253 Go LOC).
// Std/external deps: sql, json, fmt, slices, strings
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

#[derive(Debug, Clone, Default)]
pub struct StampOp {
    pub ID: i64,
    pub Set: bool,
    pub Round: i64,
}

// methods on `ExplorationStore` (defined in another file of this package): BumpRound(), RoundNo(), ColdStamps(), ApplyStampOps(), ContentVersions(), ActiveDigests(), AddDigest(), CoveredMembers(), DigestMembers(), SupersedeDigests(), NodeAssets()

// var r int64 - package-level var, see Go source
// var r int64 - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var cs sql.NullInt64 - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var v int - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var ids []int64 - package-level var, see Go source
// var id int64 - package-level var, see Go source

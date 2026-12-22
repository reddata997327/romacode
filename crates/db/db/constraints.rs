// Ported from `db/constraints.go` (85 Go LOC).
// Std/external deps: fmt, time
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

#[derive(Debug, Clone, Default)]
pub struct Constraint {
    pub ID: i64,
    pub Kind: serde_json::Value,
    pub Text: String,
    pub Origin: serde_json::Value,
    pub CreatedAt: String,
}

// methods on `ExplorationStore` (defined in another file of this package): ListConstraints(), AddConstraint(), UpdateConstraint(), DeleteConstraint()

// var out []Constraint - package-level var, see Go source
// var c Constraint - package-level var, see Go source
// var id int64 - package-level var, see Go source

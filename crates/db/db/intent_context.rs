// Ported from `db/intent_context.go` (40 Go LOC).
// Std/external deps: context
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

// methods on `ExplorationStore` (defined in another file of this package): IntentReferenceIDs()

// const r#where = `exploration_id=$1 AND dst_id=$2 AND rel='derived_from'` // non-literal, see Go source
// var id int64 - package-level var, see Go source

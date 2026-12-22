// Ported from `db/target_gate_posture.go` (34 Go LOC).
// Std/external deps: context, fmt, time
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

#[derive(Debug, Clone, Default)]
pub struct TargetGatePosture {
    pub UngatedUnfinishedTasks: i64,
    pub ExplicitOptOutTasks: i64,
    pub ObservedAt: String,
}

// methods on `DB` (defined in another file of this package): GetTargetGatePosture()

// var posture TargetGatePosture - package-level var, see Go source

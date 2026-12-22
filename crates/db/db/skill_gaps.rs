// Ported from `db/skill_gaps.go` (51 Go LOC).
// Std/external deps: context
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

#[derive(Debug, Clone, Default)]
pub struct SkillGap {
    pub Skill: String,
    pub AgentKey: String,
    pub CategoryID: i64,
    pub Misses: i64,
    pub Hits: i64,
    pub LastSeen: i64,
}

// methods on `DB` (defined in another file of this package): SkillGaps()

// var g SkillGap - package-level var, see Go source

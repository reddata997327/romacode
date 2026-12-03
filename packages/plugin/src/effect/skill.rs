//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/effect/skill.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { SkillApi } from "@romacode/client/effect/api"
//   import { Skill } from "@romacode/schema/skill"
//   import type { Effect, Types } from "effect"
//   import type { Transform } from "./registration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type SkillEditor = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SkillDomain {
    pub transform: String /* Transform<SkillEditor> */,
    pub reload: String /* () => Effect.Effect<void> */,
}

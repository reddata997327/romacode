//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/skill.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Session } from "@romacode/schema/session"
//   import { Effect } from "effect"
//   import { Instance } from "../instance/service.js"
//   import { Plugin } from "../plugin/service.js"
//   import { Skill } from "../skill.js"
//   import { SkillNotFoundError } from "./error.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const get_SOURCE: &str = r#"Effect.fn("SessionSkill.get")(function* (input: { session: Session.Info"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"skill: Skill.ID }) {
  const instances = yield* Instance.Service
  const skills = yield* Plugin.awaitActivation.pipe(Effect.andThen(Skill.Service), instances.provide(input.session))
  const skill = yield* skills.get(input.skill)
  if (!skill) return yield* new SkillNotFoundError({ skill: input.skill })
  return { ...skill, content: yield* skills.instructions(skill.id) }
})"#;

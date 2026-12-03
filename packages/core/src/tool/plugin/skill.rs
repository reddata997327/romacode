//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/plugin/skill.ts`.
//!
//! The `skill` tool: loads one available skill's instructions and resources
//! into the conversation. Resolves the skill through the registry (including
//! lazy registrations), renders the model-facing output via
//! `Skill.prepare`, and reports the skill name and directory as metadata.
//!
//! Original imports:
//!   import type { Context } from "@romacode/plugin/effect/plugin"
//!   import { ToolFailure } from "@romacode/ai/effect"
//!   import { Effect, Schema } from "effect"
//!   import { FSUtil } from "@romacode/util/fs-util"
//!   import { Skill } from "../../skill.js"
//!   import { Permission } from "../../permission.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Tool name (TypeScript: `name`).
pub const NAME: &str = "skill";

/// Parameter schema description (TypeScript: the `.annotate` description).
pub const PARAM_DESCRIPTION: &str =
    "The ID of an available skill or a skill explicitly referenced by the user";

/// Tool input (TypeScript: `Input`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Input {
    pub id: String,
}

/// Tool output (TypeScript: `Output`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Output {
    pub directory: String,
    pub content: String,
}

/// Full-tool description (TypeScript: the `description` string).
pub const DESCRIPTION: &str = "Load a specialized skill's instructions and resources into the current conversation when the task at hand matches its description.\n\nThe skill ID must match an available skill or a skill explicitly referenced by the user.";

/// Execution failure (TypeScript: `ToolFailure`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolFailure {
    pub message: String,
}

/// The unable-to-load failure (TypeScript: `unableToLoad`).
pub fn unableToLoad(name: &str, detail: Option<&str>) -> ToolFailure {
    match detail {
        Some(detail) => ToolFailure {
            message: format!("Unable to load skill {name}: {detail}"),
        },
        None => ToolFailure {
            message: format!("Unable to load skill {name}"),
        },
    }
}

/// The tool result (TypeScript: the execute return).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolResult {
    pub output: Output,
    pub content: String,
    /// Skill name and directory (TypeScript: `metadata`).
    pub name: String,
}

/// Executes the skill load (TypeScript: the `execute` closure through
/// `Skill.prepare`).
pub fn execute(input: &Input, skills: &crate::skill::Service) -> Result<ToolResult, ToolFailure> {
    let skill = skills
        .resolve(&input.id)
        .map_err(|error| unableToLoad(&input.id, Some(&error.message())))?
        .ok_or_else(|| unableToLoad(&input.id, None))?;
    let content = skills
        .instructions(&skill.id)
        .map_err(|error| unableToLoad(&input.id, Some(&error.message())))?;
    let files = skills.files(&skill.id);
    let (directory, output) = crate::skill::prepare(
        &crate::skill::Info {
            content,
            ..skill.clone()
        },
        files.as_deref(),
    );
    Ok(ToolResult {
        output: Output {
            directory: directory.clone(),
            content: output.clone(),
        },
        content: output,
        name: skill.name,
    })
}

/// Re-export of the registry's renderer (TypeScript: `toModelOutput`).
pub fn toModelOutput(skill: &crate::skill::Info, files: &[String]) -> String {
    crate::skill::toModelOutput(skill, files)
}

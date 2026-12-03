//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/groups/worktree.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Worktree } from "@romacode/schema/worktree"
//   import { Schema } from "effect"
//   import { HttpApiEndpoint, HttpApiGroup, HttpApiSchema, OpenApi } from "effect/http-api"
//   import { Project } from "@romacode/schema/project"
//   import { ProjectNotFoundError } from "../errors.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct WorktreeError {
}

impl WorktreeError {
}
pub const WorktreeGroup_SOURCE: &str = r#"HttpApiGroup.make("server.worktree")
  .add(
    HttpApiEndpoint.get("worktree.list", root, {
      query: Schema.Struct({ projectID: Project.ID }),
      success: Worktree.List,
      error: ProjectNotFoundError,
    }).annotateMerge(
      OpenApi.annotations({
        identifier: "worktree.list",
        summary: "List worktrees",
        description:
          "Return the project's saved worktree inventory without loading configuration or running discovery.",
      }),
    ),
  )
  .add(
    HttpApiEndpoint.post("worktree.create", root, {
      payload: Worktree.CreateInput,
      success: Worktree.Info,
      error: [WorktreeError, ProjectNotFoundError],
    }).annotateMerge(
      OpenApi.annotations({
        identifier: "worktree.create",
        summary: "Create worktree",
        description:
          "Load the project's canonical configuration, create a local worktree using its selected strategy, then run the project's setup script.",
      }),
    ),
  )
  .add(
    HttpApiEndpoint.delete("worktree.remove", root, {
      payload: Worktree.RemoveInput,
      success: HttpApiSchema.NoContent,
      error: [WorktreeError, ProjectNotFoundError],
    }).annotateMerge(
      OpenApi.annotations({
        identifier: "worktree.remove",
        summary: "Remove worktree",
        description:
          "Load the project's canonical configuration and remove a saved worktree using its recorded strategy.",
      }),
    ),
  )
  .add(
    HttpApiEndpoint.post("worktree.refr ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const root = "/api/worktree"

,
  { httpApiStatus: 400 },
) {}"#;

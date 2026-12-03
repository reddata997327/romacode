//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/worktree.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { durable, ephemeral, inventory } from "./event.js"
//   import { AbsolutePath, optional } from "./schema.js"
//   import { Project } from "./project.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const StrategyID_SOURCE: &str = r#"Schema.Trim.pipe(Schema.check(Schema.isNonEmpty()), Schema.brand("Worktree.StrategyID"))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type StrategyID = String /* typeof StrategyID.Type */; // original: type StrategyID = typeof StrategyID.Type
pub const CreateInput_SOURCE: &str = r#"Schema.Struct({
  projectID: Project.ID,
  from: optional(AbsolutePath),
  branch: optional(Schema.Trim.pipe(Schema.check(Schema.isNonEmpty()))),
  directory: optional(AbsolutePath).annotate({
    description:
      "Parent directory for the new worktree. Uses the project's canonical configuration, then defaults to the server's data directory under worktree/<first six project ID characters>.",
  }),
  name: optional(Schema.String),
}).annotate({ identifier: "Worktree.CreateInput" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CreateInput = String; // original interface had only unsupported members
pub const RemoveInput_SOURCE: &str = r#"Schema.Struct({
  projectID: Project.ID,
  directory: AbsolutePath,
  force: Schema.Boolean,
}).annotate({ identifier: "Worktree.RemoveInput" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type RemoveInput = String; // original interface had only unsupported members
pub const Info_SOURCE: &str = r#"Schema.Struct({
  directory: AbsolutePath,
}).annotate({ identifier: "Worktree.Info" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String; // original interface had only unsupported members
pub const Directory_SOURCE: &str = r#"Schema.Struct({
  directory: AbsolutePath,
  strategy: optional(Schema.String),
}).annotate({ identifier: "Worktree.Directory" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Directory = String; // original interface had only unsupported members
pub const ListEntry_SOURCE: &str = r#"Schema.Struct({
  directory: AbsolutePath,
  type: Schema.Literals(["root", "worktree"]),
}).annotate({ identifier: "Worktree.ListEntry" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ListEntry = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default)]
pub struct OperationError {
}

impl OperationError {
}
pub const List_SOURCE: &str = r#"Schema.Array(Directory).annotate({ identifier: "Worktree.List" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type List = String /* typeof List.Type */; // original: type List = typeof List.Type
pub const Event_SOURCE: &str = r#"{ Updated, Resolved, Definitions: inventory(Updated, Resolved) }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn adopt(_session: String /* { readonly projectID: string; readonly directory: string; readonly workspaceID?: string } */, _event________readonly_projectID__string_____readonly_directory__string_____readonly_previous__string_____readonly_adopted___ReadonlyArray_string_____: String) {
    // if (session.workspaceID) return
    //   if (
    //     session.projectID !== event.previous &&
    //     session.projectID !== Project.ID.global &&
    //     !event.adopted?.includes(session.projectID)
    //   )
    //     return
    //   if (session.projectID === event.projectID) return
    //   const normalize = (value: string) =>
    //     value
    //       .replaceAll("\\", "/")
    //       .split("/")
    //       .reduce((result, segment) => {
    //         if (!segment || segment === ".") return result
    //         if (segment === "..") return result.slice(0, result.lastIndexOf("/"))
    //         return `${result}/${segment}`
    //       }, "")
    //   const directory = normalize(session.directory)
    //   const root = normalize(event.directory)
    //   const windows = /^\/[a-z]:/i.test(root)
    //   const key = windows ? directory.toLowerCase() : directory
    //   const parent = windows ? root.toLowerCase() : root
    //   if (key !== parent && !key.startsWith(parent + "/")) return
    //   return {
    //     projectID: event.projectID,
    //     subpath: key === parent ? undefined : directory.slice(root.length + 1),
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#") {}

const Updated = ephemeral({
  type: "worktree.updated",
  schema: { projectID: Project.ID },
})

const Resolved = durable({
  type: "worktree.resolved",
  durable: { aggregate: "projectID", version: 1 },
  schema: {
    projectID: Project.ID,
    directory: AbsolutePath,
    previous: Project.ID,
    adopted: optional(Schema.Array(Project.ID)),
  },
})"#;

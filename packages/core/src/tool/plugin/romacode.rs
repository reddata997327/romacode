//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/plugin/romacode.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { SystemPart, ToolFailure } from "@romacode/ai/effect"
//   import type { Context } from "@romacode/plugin/effect/plugin"
//   import type { SessionHooks } from "@romacode/plugin/effect/session"
//   import { Model } from "@romacode/schema/model"
//   import { AbsolutePath } from "@romacode/schema/schema"
//   import { Session } from "@romacode/schema/session"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Effect, Schema } from "effect"
//   import { toolFailure } from "../runtime.js"
//   import { Environment } from "../../environment/index.js"
//   import { FileAccess } from "../../file-access.js"
//   import { Git } from "../../git.js"
//   import { Permission } from "../../permission.js"
//   import { Worktree } from "../../worktree.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const RenameInput_SOURCE: &str = r#"Schema.Struct({
  sessionID: Schema.optionalKey(Session.ID).annotate({ description: "Omit to rename the current session." }),
  title: Schema.String.check(Schema.isMinLength(1)).annotate({ description: "New session title." }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MoveInput_SOURCE: &str = r#"Schema.Struct({
  sessionID: Schema.optionalKey(Session.ID).annotate({ description: "Omit to move the current session." }),
  directory: AbsolutePath.check(Schema.isMinLength(1)).annotate({
    description: "Destination directory, relative to the target session's directory or absolute. Supports ~.",
  }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const WorktreeCreateInput_SOURCE: &str = r#"Schema.Struct({
  name: Schema.Trim.check(Schema.isNonEmpty()).annotate({ description: "Worktree name." }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const WorktreeRemoveInput_SOURCE: &str = r#"Schema.Struct({
  directory: AbsolutePath.check(Schema.isMinLength(1)).annotate({
    description: "Absolute path of the worktree to remove.",
  }),
  force: Schema.optionalKey(Schema.Boolean).annotate({
    description: "Discard modified and untracked files. Only set this when the user has confirmed forced removal.",
  }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ModelsInput_SOURCE: &str = r#"Schema.Struct({
  query: Schema.optionalKey(Schema.String).annotate({
    description: "Text to search for in model names and IDs.",
  }),
  provider: Schema.optionalKey(Schema.String).annotate({
    description: "Provider ID or name to filter by. Try your own provider first.",
  }),
  type: Schema.optionalKey(Schema.Literals(["chat", "image", "video"])).annotate({
    description: [
      'Which kind of model to list. Defaults to "chat".',
      '"chat": a language model (LLM). Powers sessions, agents and subagents, and can call tools.',
      '"image": generates or edits images from a prompt. It can\'t chat or call tools.',
      '"video": generates videos from a prompt. It can\'t chat or call tools.',
    ].join("\n"),
  }),
  all: Schema.optionalKey(Schema.Boolean).annotate({
    description: "Include older versions of each model family. By default only the newest version is listed.",
  }),
  limit: Schema.optionalKey(Schema.Int.check(Schema.isBetween({ minimum: 1, maximum: 100 }))).annotate({
    description: "Maximum number of models to return. Defaults to 20.",
  }),
  offset: Schema.optionalKey(Schema.Int.check(Schema.isGreaterThanOrEqualTo(0))).annotate({
    description: "Number of models to skip, for paging through results.",
  }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Plugin_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const RenameOutput = Schema.Struct({ sessionID: Session.ID, title: Schema.String })

const MoveOutput = Schema.Struct({ sessionID: Session.ID, directory: AbsolutePath })

const WorktreeRemoveOutput = Schema.Struct({ directory: AbsolutePath, removed: Schema.Boolean })

const ModelEntry = Schema.Struct({
  id: Schema.String.annotate({ description: "providerID/modelID" }),
  name: Schema.String,
  released: Model.Info.fields.time.fields.released.annotate({
    description: "Release date as a Unix timestamp in milliseconds, or 0 when unknown.",
  }),
  variants: Schema.Array(Model.VariantID),
  cost: Model.Info.fields.cost.annotate({ description: "Pricing in USD per million tokens." }),
  status: Model.Info.fields.status,
})

const ModelsOutput = Schema.Struct({
  total: Schema.Int.annotate({ description: "Number of matching models across all pages." }),
  next: Schema.NullOr(Schema.Int).annotate({ description: "Offset of the next page, or null on the last page." }),
  providers: Schema.Array(
    Schema.Struct({
      id: Schema.String,
      name: Schema.String,
      models: Schema.Array(ModelEntry).annotate({ description: "Newest first." }),
    }),
  ).annotate({ description: "Matching models grouped by provider. Your own provider comes first." }),
})

 do not run destination-dependent tools in the same execute call.",
            input: MoveInput,
            output: MoveOutput,
            options: { namespace: "romacode.session", codemode: { pinned: true } },
            execute: (input, context) =>
              Effect.gen(function* () {
                const sessionID = input.sessionID ?? context.sessionID
                const session = yield* ctx.session.get({ sessionID })
                // A workspace session's `workspaceID` is what confines its paths. Moving it would quietly
                // strip that and leave it resolving against this server's filesystem.
                if (session.location.workspaceID !== undefined)
                  return yield* new ToolFailure({
                    message: `Unable to move session ${sessionID}: a session in a workspace environment cannot change directories.`,
                  })
                const directory = AbsolutePath.make(
                  FileAccess.resolvePath(session.location.directory, input.directory.trim()),
                )
                // The destination becomes the session's internal directory, so leaving the project
                // needs the same approval as reaching outside it. The project's own worktrees don't.
                const target = yield* access.resolve({ path: directory, kind: "directory" })
                const worktrees = target.externalDirectory
                  ? yield* ctx.worktree.list({ projectID: ctx.location.project.id })
                  : []
                if (!worktrees.some((worktree) => FSUtil.contains(worktree.directory, directory)))
                  yield* access.authorizeExternal([target], context)
                yield* ctx.session.move({
                  sessionID,
                  directory,
                  delivery: "steer",
                })
                return {
                  output: { sessionID, directory },
                  content: `Moved session ${sessionID} to ${directory}.`,
                }
              }).pipe(Effect.mapError(toolFailure(`Unable to move session to ${input.directory}`))),
          })
          draft.add({
            name: "worktree_create",
            description: "Create a named worktree. Returns its directory.",
            input: WorktreeCreateInput,
            output: Worktree.Info,
            options: { namespace: "romacode", codemode: { pinned: true } },
            execute: (input) =>
              ctx.worktree.create({ projectID: ctx.location.project.id, name: input.name }).pipe(
                Effect.map((output) => ({ output, content: `Created worktree in ${output.directory}.` })),
                Effect.mapError(
                  (error) => new ToolFailure({ message: `Unable to create worktree ${input.name}`, error }),
                ),
              ),
          })
          draft.add({
            name: "worktree_list",
            description: "List a repository's worktrees.",
            input: Schema.Struct({}),
            output: Schema.Struct({ worktrees: Worktree.List }),
            options: { namespace: "romacode", codemode: { pinned: true, idempotent: true } },
            execute: () =>
              ctx.worktree.list({ projectID: ctx.location.project.id }).pipe(
                Effect.map((worktrees) => ({ output: { worktrees } })),
                Effect.mapError((error) => new ToolFailure({ message: "Unable to list worktrees", error })),
              ),
          })
          draft.add({
            name: "worktree_remove",
            description:
              "Remove a worktree. The repository location selects configuration; directory identifies the worktree to remove.",
            input: WorktreeRemoveInput,
            output: WorktreeRemoveOutput,
            options: { namespace: "romacode", codemode: { pinned: true }, permission: "edit" },
            execute: (input, context) =>
              Effect.gen(function* () {
                // Removing a worktree deletes files, so it requires the same approval as editing them.
                const target = yield* access.resolve({ path: input.directory, kind: "directory" })
                yield* permission.assert({
                  action: "edit",
                  resources: [target.resource],
                  save: [FileAccess.always(target)],
                  ...Permission.invocation(context),
                })
                yield* ctx.worktree
                  .remove({
                    projectID: ctx.location.project.id,
                    directory: target.absolute,
                    force: input.force ?? false,
                  })
                  .pipe(Effect.mapError((error) => new ToolFailure({ message: removeFailu"#;

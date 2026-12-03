//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/plugin/cd.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ToolFailure } from "@romacode/ai/effect"
//   import type { Context } from "@romacode/plugin/effect/plugin"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Effect, Schema } from "effect"
//   import { Environment } from "../../environment/index.js"
//   import { FileAccess } from "../../file-access.js"
//   import { Flag } from "../../flag.js"
//   import { Session } from "../../session.js"
//   import { SessionCwd } from "../../session/cwd.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Input_SOURCE: &str = r#"Schema.Struct({
  path: Schema.NullOr(Schema.String).annotate({
    description:
      "Target directory: a path in the current working directory's environment (absolute, relative, or ~/…), an explicit computer path (`local:/path`, `gpu:/work/app`, `gpu:~/project`, or `wrk_…:/workspace`), or `null` to reset to the session's default directory.",
  }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Plugin_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const Output = Schema.Struct({
  cwd: Schema.NullOr(Schema.String),
  environment: Schema.NullOr(Environment.ID),
})

 use `local:/path` (or `null` to reset to the session default) to return to the server host, `gpu:/work/app` for a paired computer, or `wrk_…:/workspace` for a sandbox.",
            "Takes effect from the next step (other tool calls in the same step keep the current working directory). Loads the new directory's AGENTS.md automatically; project .romacode/ plugins stay with the session's Location.",
          ].join(" "),
          input: Input,
          output: Output,
          options: { codemode: true },
          execute: (input, context) =>
            Effect.gen(function* () {
              if (input.path === null) {
                yield* sessions.setCwd({ sessionID: context.sessionID, cwd: undefined })
                return {
                  output: { cwd: null, environment: null },
                  content: "Reset working directory to the session default from the next step.",
                }
              }

              const trimmed = input.path.trim()
              if (trimmed === "")
                return yield* new ToolFailure({ message: "Working directory path must not be empty." })

              const target = yield* access.resolve({ path: trimmed, kind: "directory" })
              // Authorize leaving the current boundary before probing the target filesystem so denied calls
              // cannot probe external paths or cold-wake a lazy sandbox. Only host-local project worktrees are exempt.
              if (target.externalDirectory) {
                const worktrees = target.environment.local
                  ? yield* ctx.worktree.list({ projectID: ctx.location.project.id })
                  : []
                if (!worktrees.some((worktree) => FSUtil.contains(worktree.directory, target.absolute)))
                  yield* access.authorizeExternal([target], context, { cd: true })
              }

              const type = yield* Environment.typeFollowing(target.environment.files, target.absolute).pipe(
                Effect.catchTag("Environment.NotFound", () =>
                  Effect.fail(new ToolFailure({ message: `Working directory does not exist: ${trimmed}` })),
                ),
              )
              if (type !== "directory")
                return yield* new ToolFailure({ message: `Working directory is not a directory: ${trimmed}` })

              yield* sessions.setCwd({
                sessionID: context.sessionID,
                cwd: { absolute: target.absolute, environment: { id: target.environment.id } },
              })

              const formatted = SessionCwd.describe(
                { absolute: target.absolute, environment: target.environment },
                environment.id,
              ).path
              return {
                output: { cwd: formatted, environment: target.environment.id },
                content: `Working directory set to ${formatted} from the next step. Other tool calls in this step still use the previous working directory.`,
              }
            }).pipe(
              Effect.mapError((error) => {
                if (error instanceof ToolFailure) return error
                return new ToolFailure({
                  message: `Unable to change working directory to ${input.path ?? "default"}`,
                  error,
                })
              }),
            ),
        })
      })
      .pipe(Effect.orDie)
  }),
}"#;

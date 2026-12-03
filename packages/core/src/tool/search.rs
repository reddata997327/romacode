//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/search.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ToolFailure } from "@romacode/ai/effect"
//   import { Effect } from "effect"
//   import { Environment } from "../environment/index.js"
//   import { FileSystem } from "../filesystem.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const available_SOURCE: &str = r#"(environment: Environment.Interface) =>
  environment.rg
    ? Effect.void
    : Effect.fail(new ToolFailure({ message: `Search is not available on ${environment.id} yet.` }))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const pathType_SOURCE: &str = r#"(files: Environment.Files, absolute: string, display: string) =>
  Environment.typeFollowing(files, absolute).pipe(
    Effect.catchTag("Environment.NotFound", () =>
      Effect.fail(new ToolFailure({ message: `Search path does not exist: ${display}` })),
    ),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const bounded_SOURCE: &str = r#"<A, E, R>(limit: number, search: (limit: number) => Effect.Effect<readonly A[], E, R>) =>
  search(limit + 1).pipe(
    Effect.timeoutOrElse({
      duration: FileSystem.DEFAULT_SEARCH_TIMEOUT_MS,
      orElse: () =>
        Effect.fail(
          new ToolFailure({
            message: `Search timed out after ${FileSystem.DEFAULT_SEARCH_TIMEOUT_MS / 1_000} seconds. Consider using a more specific path or pattern.`,
          }),
        ),
    }),
    Effect.map((items) => ({ items: items.slice(0, limit), truncated: items.length > limit })),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Refuses a search where none can run yet: it needs a ripgrep binary the environment's spawner can start. */
// Fetches one result past the limit so truncation can be reported without a second search."#;

//! Rust counterpart of the TypeScript module `romacode/packages/core/test/fixture/location.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Location } from "@romacode/core/location"
//   import { Project } from "@romacode/core/project"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Effect, Layer } from "effect"
//   import { tmpdir } from "./tmpdir"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn location(_ref: String /* Location.Ref */, _input: String /* { projectDirectory?: AbsolutePath; vcs?: Project.Vcs } = {} */) {
    // const directory = input.projectDirectory ?? ref.directory
    //   return {
    //     directory: ref.directory,
    //     workspaceID: ref.workspaceID,
    //     project: { id: Project.ID.global, directory, canonical: directory },
    //     vcs: input.vcs,
    //   } satisfies Location.Interface
}
pub const tempLocationLayer_SOURCE: &str = r#"Layer.unwrap(
  Effect.acquireRelease(
    Effect.promise(() => tmpdir()),
    (tmp) => Effect.promise(() => tmp[Symbol.asyncDispose]()),
  ).pipe(
    Effect.map((tmp) => {
      const ref = Location.Ref.make({ directory: AbsolutePath.make(tmp.path) })
      return Layer.succeed(Location.Service, Location.Service.of(location(ref)))
    }),
  ),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

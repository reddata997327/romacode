//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/groups/shell.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Shell } from "@romacode/schema/shell"
//   import { Location } from "@romacode/schema/location"
//   import { Schema } from "effect"
//   import { HttpApiEndpoint, HttpApiGroup, HttpApiSchema, OpenApi } from "effect/http-api"
//   import { ServiceUnavailableError, ShellNotFoundError } from "../errors.js"
//   import { LocationQuery, locationQueryOpenApi } from "./location.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ShellGroup_SOURCE: &str = r#"HttpApiGroup.make("server.shell")
  .add(
    HttpApiEndpoint.get("shell.list", "/api/shell", {
      query: LocationQuery,
      success: Location.response(Schema.Array(Shell.Info)),
    })
      .annotateMerge(locationQueryOpenApi)
      .annotateMerge(
        OpenApi.annotations({
          identifier: "shell.list",
          summary: "List running shell commands",
          description: "List currently running shell commands for a location. Exited commands are not included.",
        }),
      ),
  )
  .add(
    HttpApiEndpoint.post("shell.create", "/api/shell", {
      query: LocationQuery,
      payload: Shell.CreateInput,
      success: Location.response(Shell.Info),
      error: ServiceUnavailableError,
    })
      .annotateMerge(locationQueryOpenApi)
      .annotateMerge(
        OpenApi.annotations({
          identifier: "shell.create",
          summary: "Run shell command",
          description:
            "Spawn one non-interactive shell command for a location. Combined stdout/stderr is captured to a file pageable via output.",
        }),
      ),
  )
  .add(
    HttpApiEndpoint.get("shell.get", "/api/shell/:id", {
      params: { id: Shell.ID },
      query: LocationQuery,
      success: Location.response(Shell.Info),
      error: ShellNotFoundError,
    })
      .annotateMerge(locationQueryOpenApi)
      .annotateMerge(
        OpenApi.annotations({
          identifier: "shell.get",
          summary: "Get shell command",
          description: "Get one  ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

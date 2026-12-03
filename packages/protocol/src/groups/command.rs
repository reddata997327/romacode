//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/groups/command.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Command } from "@romacode/schema/command"
//   import { Location } from "@romacode/schema/location"
//   import { Schema } from "effect"
//   import { HttpApiEndpoint, HttpApiGroup, OpenApi } from "effect/http-api"
//   import { LocationQuery, locationQueryOpenApi } from "./location.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const CommandGroup_SOURCE: &str = r#"HttpApiGroup.make("server.command")
  .add(
    HttpApiEndpoint.get("command.list", "/api/command", {
      query: LocationQuery,
      success: Location.response(Schema.Array(Command.Info)),
    })
      .annotateMerge(locationQueryOpenApi)
      .annotateMerge(
        OpenApi.annotations({
          identifier: "command.list",
          summary: "List commands",
          description: "Retrieve currently registered commands.",
        }),
      ),
  )
  .annotateMerge(
    OpenApi.annotations({
      title: "command",
      description: "Experimental command routes.",
    }),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

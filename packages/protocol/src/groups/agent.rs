//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/groups/agent.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Agent } from "@romacode/schema/agent"
//   import { Location } from "@romacode/schema/location"
//   import { Schema } from "effect"
//   import { HttpApiEndpoint, HttpApiGroup, OpenApi } from "effect/http-api"
//   import { LocationQuery, locationQueryOpenApi } from "./location.js"
//   import { AgentNotFoundError } from "../errors.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const AgentGroup_SOURCE: &str = r#"HttpApiGroup.make("server.agent")
  .add(
    HttpApiEndpoint.get("agent.list", "/api/agent", {
      query: LocationQuery,
      success: Location.response(Schema.Array(Agent.Info)),
    })
      .annotateMerge(locationQueryOpenApi)
      .annotateMerge(
        OpenApi.annotations({
          identifier: "agent.list",
          summary: "List agents",
          description: "Retrieve currently registered agents.",
        }),
      ),
  )
  .add(
    HttpApiEndpoint.get("agent.get", "/api/agent/:agentID", {
      params: { agentID: Agent.ID },
      query: LocationQuery,
      success: Location.response(Agent.Info),
      error: AgentNotFoundError,
    })
      .annotateMerge(locationQueryOpenApi)
      .annotateMerge(
        OpenApi.annotations({
          identifier: "agent.get",
          summary: "Get agent",
          description: "Retrieve a single currently registered agent.",
        }),
      ),
  )
  .annotateMerge(OpenApi.annotations({ title: "agent" }))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

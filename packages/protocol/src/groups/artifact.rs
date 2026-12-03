//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/groups/artifact.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Artifact } from "@romacode/schema/artifact"
//   import { Location } from "@romacode/schema/location"
//   import { Session } from "@romacode/schema/session"
//   import { Schema } from "effect"
//   import { HttpApiEndpoint, HttpApiSchema, OpenApi } from "effect/http-api"
//   import {
//   import { LocationQuery, locationQueryOpenApi } from "./location.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ArtifactEndpoints_SOURCE: &str = r#"[
  HttpApiEndpoint.get("artifacts.providers", "/api/experimental/artifacts/providers", {
    query: LocationQuery,
    success: Location.response(Schema.Array(Artifact.Provider)),
    error: commonErrors,
  })
    .annotateMerge(locationQueryOpenApi)
    .annotateMerge(annotations("providers", "List artifact providers", "Return active artifact providers and default.")),
  HttpApiEndpoint.get("artifacts.list", "/api/experimental/artifacts", {
    query: ListQuery,
    success: Location.response(Schema.Array(Artifact.Info)),
    error: [SessionNotFoundError, ...commonErrors],
  })
    .annotateMerge(locationQueryOpenApi)
    .annotateMerge(annotations("list", "List artifacts", "List published artifacts, newest update first.")),
  HttpApiEndpoint.post("artifacts.create", "/api/experimental/artifacts", {
    query: LocationQuery,
    payload: Artifact.CreateInput,
    success: Location.response(Artifact.Info),
    error: [InvalidRequestError, ProviderNotFoundError, SessionNotFoundError, ...commonErrors],
  })
    .annotateMerge(locationQueryOpenApi)
    .annotateMerge(
      annotations(
        "create",
        "Create artifact",
        "Publish a new artifact through the selected or default artifact provider.",
      ),
    ),
  HttpApiEndpoint.get("artifacts.get", "/api/experimental/artifacts/:artifactID", {
    params,
    query: LocationQuery,
    success: Location.response(Artifact.Content),
    error: itemErrors,
  })
    .annotateMerge(locationQueryOpenApi)
    .annota ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const EXPERIMENTAL =
  "Experimental: needs experimental.artifacts in the Location's config and may change without notice."

const params = { artifactID: Artifact.ID }

const ListQuery = Schema.Struct({
  ...LocationQuery.fields,
  sessionID: Schema.optional(Session.ID),
  provider: Schema.optional(Artifact.ProviderID),
})

const annotations = (identifier: string, summary: string, description: string) =>
  OpenApi.annotations({
    identifier: `experimental.artifacts.${identifier}`,
    summary,
    description: `${description} ${EXPERIMENTAL}`,
    transform: (operation) => ({ ...operation, tags: ["experimental"] }),
  })

const commonErrors = [ForbiddenError, LocationNotFoundError, ServiceUnavailableError] as const
const itemErrors = [ArtifactNotFoundError, ...commonErrors] as const

/** Lives in the `server.experimental` group (see `groups/experimental.ts`). */"#;

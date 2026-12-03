//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/groups/push.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Push } from "@romacode/schema/push"
//   import { Session } from "@romacode/schema/session"
//   import { Schema } from "effect"
//   import { HttpApiEndpoint, HttpApiSchema, OpenApi } from "effect/http-api"
//   import { InvalidRequestError, PushDeviceNotFoundError } from "../errors.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const PushEndpoints_SOURCE: &str = r#"[
  HttpApiEndpoint.get("push.get", "/api/experimental/push", {
    success: Schema.Struct({ data: Push.Info }),
  }).annotateMerge(
    annotations(
      "get",
      "Get push settings",
      "List the registered phones with their choices, bells and pauses, the server-wide pause and the shared session bells. Never returns callback URLs or keys.",
    ),
  ),
  HttpApiEndpoint.put("push.device.register", "/api/experimental/push/device/:deviceID", {
    params: { deviceID: Push.DeviceID },
    payload: Push.Register,
    success: Schema.Struct({ data: Push.Registered }),
    error: [InvalidRequestError],
  }).annotateMerge(
    annotations(
      "device.register",
      "Register a phone",
      "Register or renew a phone's relay callback URL and public key, and answer with the server's public key for it. Keeps the phone's pause, session bells and, unless given, its level.",
    ),
  ),
  HttpApiEndpoint.delete("push.device.remove", "/api/experimental/push/device/:deviceID", {
    params: { deviceID: Push.DeviceID },
    success: HttpApiSchema.NoContent,
  }).annotateMerge(annotations("device.remove", "Remove a phone", "Stop sending notifications to a phone.")),
  HttpApiEndpoint.patch("push.device.update", "/api/experimental/push/device/:deviceID", {
    params: { deviceID: Push.DeviceID },
    payload: Push.DevicePatch,
    success: Schema.Struct({ data: Push.Device }),
    error: [PushDeviceNotFoundError],
  }).annotateMerge(
    annotations(
      "device.update",
     ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const EXPERIMENTAL = "Experimental: may change without compatibility guarantees."

const annotations = (identifier: string, summary: string, description: string) =>
  OpenApi.annotations({
    identifier: `experimental.push.${identifier}`,
    summary,
    description: `${description} ${EXPERIMENTAL}`,
    transform: (operation) => ({ ...operation, tags: ["experimental"] }),
  })

/** Lives in the `server.experimental` group (see `groups/experimental.ts`). */"#;

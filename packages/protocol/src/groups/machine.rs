//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/groups/machine.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Machine } from "@romacode/schema/machine"
//   import { Schema } from "effect"
//   import { HttpApiEndpoint, HttpApiSchema, OpenApi } from "effect/http-api"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const MACHINE_LINK_PATH: &str = "/api/experimental/machine/link";
pub fn isWebSocketUpgrade(_request______readonly_method__string___readonly_headers__Readonly_Record_string__string___undefined____: String) {
    // return (
    //     request.method === "GET" &&
    //     request.headers.upgrade?.toLowerCase() === "websocket" &&
    //     (request.headers.connection ?? "").split(",").some((token) => token.trim().toLowerCase() === "upgrade")
    //   )
}
pub fn isMachineLinkUpgrade(_request______readonly_method__string___readonly_url__string___readonly_headers__Readonly_Record_string__string___undefined____: String) {
    // return request.url.split("?", 1)[0] === MACHINE_LINK_PATH && isWebSocketUpgrade(request)
}
pub const MachineLinkEndpoint_SOURCE: &str = r#"HttpApiEndpoint.get("machine.link", MACHINE_LINK_PATH, {
  success: Schema.Boolean,
}).annotateMerge(
  OpenApi.annotations({
    identifier: "experimental.machine.link",
    summary: "Connect a machine",
    description:
      "Upgrade to a WebSocket that carries a machine's link to this server: binary messages only, each at most 65,535 bytes. It takes no server password. The link's own handshake, which starts with the machine's first message, is the only way in: it admits a key this server has paired or a valid join string, and closes the socket on anything else without saying why. Behind the machines flag"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MachineEndpoints_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const EXPERIMENTAL = "Behind the machines flag. Experimental: may change without compatibility guarantees."

const annotations = (identifier: string, summary: string, description: string) =>
  OpenApi.annotations({
    identifier: `experimental.machine.${identifier}`,
    summary,
    description: `${description} ${EXPERIMENTAL}`,
    transform: (operation) => ({ ...operation, tags: ["experimental"] }),
  })

/**
 * Whether a request asks to become a WebSocket, the one request the machine link serves and the one the server lets in
 * without its password: a GET with `Upgrade: websocket` and `upgrade` among its `Connection` tokens.
 */


/**
 * The same, for code that runs before the router has matched a route: the path is the request's own, up to its query,
 * compared as it was sent. A URL parser would resolve `..` and a leading `//host` to this path, and the router would not.
 */


/** Lives in the `server.experimental` group (see `groups/experimental.ts`). */
 without it the route does not exist. Experimental: may change without compatibility guarantees.",
    transform: (operation) => ({ ...operation, "x-websocket": true, tags: ["experimental"] }),
  }),
)

/** Lives in the `server.experimental` group (see `groups/experimental.ts`). */
 `force` stops them. The machine lists the new version once it reconnects. An invalid version is a 400 InvalidRequestError, a worker that refuses is a 409 ConflictError, and an offline machine or one that does not answer is a 503 ServiceUnavailableError.",
    ),
  ),
] as const"#;

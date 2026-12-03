//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/simulation/image.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { RpcGroup } from "effect/rpc"
//   import { type Handshake, JsonRpc, request } from "../simulation.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Surface_SOURCE: &str = r#""image" satisfies Handshake.Surface"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Capabilities: Vec<&str> = vec!["ui.captureImage"];
pub type Capability = String /* (typeof Capabilities)[number] */; // original: type Capability = (typeof Capabilities)[number]
pub const CapturedFrame_SOURCE: &str = r#"Schema.Struct({
  format: Schema.Literal("png"),
  width: Schema.Int.check(Schema.isGreaterThan(0)),
  height: Schema.Int.check(Schema.isGreaterThan(0)),
  /** Device pixels per logical point. */
  scale: Schema.Number.check(Schema.isGreaterThan(0)),
  data: Schema.String.check(Schema.isBase64()),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CapturedFrame = String; // original interface had only unsupported members
pub const Request_SOURCE: &str = r#"Schema.Struct({ ...JsonRpc.RequestFields, method: Schema.Literal("ui.captureImage") })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Request = String /* Schema.Schema.Type<typeof Request> */; // original: type Request = Schema.Schema.Type<typeof Request>
pub const Rpcs_SOURCE: &str = r#"RpcGroup.make(request("ui.captureImage", { success: CapturedFrame }))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The image surface: a frontend that draws pixels (Romacode in Rune). Coordinates and sizes in the core
 * protocol are logical points.
 */
/** `ui.captureImage`: the frontend's frame as it drew it, `width` by `height` device pixels. */"#;

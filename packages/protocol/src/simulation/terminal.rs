//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/simulation/terminal.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { RpcGroup } from "effect/rpc"
//   import { type Handshake, JsonRpc, request } from "../simulation.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Surface_SOURCE: &str = r#""terminal" satisfies Handshake.Surface"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Capabilities_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Capability = String /* (typeof Capabilities)[number] */; // original: type Capability = (typeof Capabilities)[number]
pub const Color_SOURCE: &str = r#"Schema.Tuple([Schema.Number, Schema.Number, Schema.Number, Schema.Number])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Color = String /* Schema.Schema.Type<typeof Color> */; // original: type Color = Schema.Schema.Type<typeof Color>
pub const CapturedImage_SOURCE: &str = r#"Schema.Struct({
  x: Schema.Number,
  y: Schema.Number,
  width: Schema.Number,
  height: Schema.Number,
  pixelWidth: Schema.Number,
  pixelHeight: Schema.Number,
  rgba: Schema.String.check(Schema.isBase64()),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CapturedImage = String; // original interface had only unsupported members
pub const CapturedFrame_SOURCE: &str = r#"Schema.Struct({
  cols: Schema.Number,
  rows: Schema.Number,
  cursor: Schema.Tuple([Schema.Number, Schema.Number]),
  lines: Schema.Array(
    Schema.Struct({
      spans: Schema.Array(
        Schema.Struct({
          text: Schema.String,
          fg: Color,
          bg: Color,
          attributes: Schema.Number,
          width: Schema.Number,
        }),
      ),
    }),
  ),
  images: Schema.optionalKey(Schema.Array(CapturedImage)),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CapturedFrame = String; // original interface had only unsupported members
pub const RecordingFinish_SOURCE: &str = r#"Schema.String"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type RecordingFinish = String /* Schema.Schema.Type<typeof RecordingFinish> */; // original: type RecordingFinish = Schema.Schema.Type<typeof RecordingFinish>
pub const Request_SOURCE: &str = r#"Schema.Struct({
  ...JsonRpc.RequestFields,
  method: Schema.Literals(["ui.capture", "ui.recording.finish"]),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Request = String /* Schema.Schema.Type<typeof Request> */; // original: type Request = Schema.Schema.Type<typeof Request>
pub const Rpcs_SOURCE: &str = r#"RpcGroup.make(
  request("ui.capture", { success: CapturedFrame }),
  request("ui.recording.finish", { success: RecordingFinish }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The terminal surface: a frontend that draws cells (the Romacode TUI). Coordinates and sizes in the core
 * protocol are cells. A `ui` endpoint whose handshake declares no surface is a terminal.
 */
 `ui.recording.finish` returns the timeline. */
  "ui.recording.finish",
  /** The recording timeline includes pointer events, in cells. */
  "ui.recording.pointer",
] as const satisfies ReadonlyArray<Handshake.Capability>


/** `ui.capture`: the frontend's cells, with any images drawn over them. */


/** `ui.recording.finish`: the path of the finished terminal output timeline. */"#;

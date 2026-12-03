//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/simulation.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import { Rpc, RpcGroup } from "effect/rpc"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct SimulationRequestError {
}

impl SimulationRequestError {
}
pub const request_SOURCE: &str = r#"<
  const Tag extends string,
  Payload extends Schema.Top | Schema.Struct.Fields = typeof Schema.Void,
  Success extends Schema.Top = typeof Schema.Void,
>(
  tag: Tag,
  options?: {
    readonly payload?: Payload
    readonly success?: Success
  },
) => Rpc.make(tag, { ...options, error: SimulationRequestError })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const UiRpcs_SOURCE: &str = r#"RpcGroup.make(
  request("simulation.handshake", { payload: Handshake.Params, success: Handshake.Response }),
  request("ui.state", { success: Frontend.State }),
  request("ui.snapshot", { success: Frontend.SemanticSnapshot }),
  request("ui.matches", { payload: Frontend.MatchesParams, success: Frontend.Matches }),
  request("ui.type", { payload: Frontend.TypeParams, success: Frontend.State }),
  request("ui.press", { payload: Frontend.PressParams, success: Frontend.State }),
  request("ui.enter", { success: Frontend.State }),
  request("ui.arrow", { payload: Frontend.ArrowParams, success: Frontend.State }),
  request("ui.focus", { payload: Frontend.FocusParams, success: Frontend.State }),
  request("ui.click", { payload: Frontend.ClickParams, success: Frontend.State }),
  request("ui.mouse", { payload: Frontend.MouseParams, success: Frontend.State }),
  request("ui.resize", { payload: Frontend.ResizeParams, success: Frontend.State }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const BackendRpcs_SOURCE: &str = r#"RpcGroup.make(
  request("simulation.handshake", { payload: Handshake.Params, success: Handshake.Response }),
  request("llm.attach", { success: Backend.Attached }),
  request("llm.pending", { success: Backend.Pending }),
  request("llm.chunk", { payload: Backend.ChunkParams, success: Backend.Ok }),
  request("llm.finish", { payload: Backend.FinishPayload, success: Backend.Ok }),
  request("llm.disconnect", { payload: Backend.DisconnectParams, success: Backend.Ok }),
  request("tool.attach", { payload: Backend.ToolAttachParams, success: Backend.Attached }),
  request("tool.update", { payload: Backend.ToolUpdateParams, success: Backend.Ok }),
  request("tool.finish", { payload: Backend.ToolFinishParams, success: Backend.Ok }),
  request("tool.fail", { payload: Backend.ToolFailParams, success: Backend.Ok }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const JsonRpcID = Schema.Union([Schema.String, Schema.Number, Schema.Null])
const decodeJson = Schema.decodeUnknownSync(Schema.Json)

export namespace JsonRpc {
  export const RequestFields = {
    jsonrpc: Schema.Literal("2.0"),
    id: Schema.optional(JsonRpcID),
  }
  export const Request = Schema.Struct({
    ...RequestFields,
    method: Schema.String,
    params: Schema.optional(Schema.Json),
  })
  export interface Request extends Schema.Schema.Type<typeof Request> {}

  export const ErrorObject = Schema.Struct({
    code: Schema.Number,
    message: Schema.String,
    data: Schema.optional(Schema.Json),
  })

  export const Response = Schema.Union(
    [
      Schema.Struct({
        jsonrpc: Schema.Literal("2.0"),
        id: JsonRpcID,
        result: Schema.Json,
        error: Schema.optionalKey(Schema.Never),
      }),
      Schema.Struct({
        jsonrpc: Schema.Literal("2.0"),
        id: JsonRpcID,
        result: Schema.optionalKey(Schema.Never),
        error: ErrorObject,
      }),
    ],
    { mode: "oneOf" },
  )
  export type Response = Schema.Schema.Type<typeof Response>

  export const decodeRequest = Schema.decodeUnknownSync(Request)

  export function success(id: Request["id"], result: unknown): Response | undefined {
    if (id === undefined) return undefined
    return { jsonrpc: "2.0", id, result: decodeJson(result) }
  }

  export function failure(id: Request["id"], error: unknown): Response {
    return {
      jsonrpc: "2.0",
      id: id ?? null,
      error: {
        code: -32000,
        message: error instanceof Error ? error.message : String(error),
      },
    }
  }
}

) {}

/** One simulation RPC: every request fails with `SimulationRequestError`. Surface modules build their groups with it. */
export namespace Handshake {
  export const ProtocolVersion = Schema.Literal(1)
  export type ProtocolVersion = Schema.Schema.Type<typeof ProtocolVersion>

  export const Capability = Schema.NonEmptyString
  export type Capability = Schema.Schema.Type<typeof Capability>

  export const EndpointRole = Schema.Literals(["ui", "backend"])
  export type EndpointRole = Schema.Schema.Type<typeof EndpointRole>

  /**
   * What a `ui` endpoint draws, declared in its handshake response. Each surface has a schema module next to
   * this one (`simulation/terminal`, `simulation/image`) with its own capabilities and RPC group; a new surface
   * adds a module. Absent means `DefaultSurface`, so endpoints from before surfaces keep working.
   */
  export const Surface = Schema.NonEmptyString
  export type Surface = Schema.Schema.Type<typeof Surface>
  export const DefaultSurface = "terminal" satisfies Surface

  /** The surface a handshake response declares. */
  export const surfaceOf = (response: { readonly surface?: Surface }): Surface => response.surface ?? DefaultSurface

  export const Identity = Schema.Struct({
    name: Schema.NonEmptyString,
    version: Schema.NonEmptyString,
  })
  export interface Identity extends Schema.Schema.Type<typeof Identity> {}

  export const Params = Schema.Struct({
    client: Identity,
    expectedRole: EndpointRole,
    offeredVersions: Schema.Array(Schema.Int.check(Schema.isGreaterThan(0))).check(
      Schema.isMinLength(1),
      Schema.isUnique(),
    ),
    requiredCapabilities: Schema.Array(Capability).check(Schema.isUnique()),
    optionalCapabilities: Schema.Array(Capability).check(Schema.isUnique()),
  })
  export interface Params extends Schema.Schema.Type<typeof Params> {}

  export const Response = Schema.Struct({
    protocolVersion: ProtocolVersion,
    role: EndpointRole,
    server: Identity,
    capabilities: Schema.Array(Capability).check(Schema.isUnique()),
    surface: Schema.optionalKey(Surface),
  })
  export interface Response extends Schema.Schema.Type<typeof Response> {}

  export const Request = Schema.Struct({
    ...JsonRpc.RequestFields,
    method: Schema.Literal("simulation.handshake"),
    params: Params,
  })
  export interface Request extends Schema.Schema.Type<typeof Request> {}

  export interface DispatchAction {
    readonly role: EndpointRole
    readonly server: Identity
    readonly capabilities: ReadonlyArray<Capability>
    readonly surface?: Surface
  }

  export class RoleMismatchError extends Schema.TaggedError<RoleMismatchError>()(
    "SimulationHandshake.RoleMismatchError",
    {
      expected: EndpointRole,
      actual: EndpointRole,
      message: Schema.String,
    },
  ) {}

  export class UnsupportedProtocolError extends Schema.TaggedError<UnsupportedProtocolError>()(
    "SimulationHandshake.UnsupportedProtocolError",
    {
      offered: Schema.Array(Schema.Number),
      supported: Schema.Array(ProtocolVersion),
      message: Schema.String,
    },
  ) {}

  export class MissingCapabilityError extends Schema.TaggedError<MissingCapabilityError>()(
    "SimulationHandshake.MissingCapabilityError",
    {
      missing: Schema.Array(Capability),
      message: Schema.String,
    },
  ) {}

  export function dispatch(action: DispatchAction, params: Params) {
    return Effect.gen(function* () {
      if (params.expectedRole !== action.role) {
        return yield* Effect.fail(
          new RoleMismatchError({
            expected: params.expectedRole,
            actual: action.role,
            message: `Expected simulation endpoint role ${params.expectedRole}, received ${action.role}`,
          }),
        )
      }
      if (!params.offeredVersions.includes(1)) {
        return yield* Effect.fail(
          new UnsupportedProtocolError({
            offered: params.offeredVersions,
            supported: [1],
            message: "No mutually supported simulation protocol version",
          }),
        )
      }
      const installed = new Set(action.capabilities)
      const missing = params.requiredCapabilities.filter((capability) => !installed.has(capability))
      if (missing.length > 0) {
        return yield* Effect.fail(
          new MissingCapabilityError({
    "#;

//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/route/client.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Cause, Effect, Option, Schema, Stream } from "effect"
//   import { Auth } from "./auth.js"
//   import { Endpoint, type EndpointPatch } from "./endpoint.js"
//   import { RequestExecutor } from "./executor.js"
//   import { Framing } from "./framing.js"
//   import { HttpTransport } from "./transport/index.js"
//   import type { HttpMiddleware, Transport, TransportRuntime, WebSocketChannelExecutor } from "./transport/index.js"
//   import type { Protocol } from "./protocol.js"
//   import { applyCachePolicy } from "../cache-policy.js"
//   import { applyEffortUpdates } from "../effort-updates.js"
//   import { mapToolUpdates, planToolUpdates, type ToolUpdateEncoding } from "../tool-updates.js"
//   import { normalizeToolHistory } from "../tool-history.js"
//   import { sanitizeSurrogates } from "../utils/sanitize.js"
//   import * as ProviderShared from "../protocols/shared.js"
//   import { ToolSchemaProjection } from "../protocols/utils/tool-schema.js"
//   import type { LanguageModelSanitizerCompatibility, ProtocolID, ProviderOptions } from "../schema/index.js"
//   import type { LLMRequestInput } from "../llm.js"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RouteBody {
    pub schema: String /* Schema.Codec<Body, unknown> */,
    pub from: String /* (request: LLMRequest) => Effect.Effect<Body, AIError> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Route {
    pub compact: Compact,
    pub id: String,
    pub provider: Option<ProviderID>,
    pub providerMetadataKey: Option<String>,
    pub protocol: ProtocolID,
    pub endpoint: String /* Endpoint.Definition<Body> */,
    pub headers: Option<String /* (input: { readonly request: LLMRequest }) => Record<string, string> */>,
    pub transport: String /* Transport<Body, Prepared, unknown> */,
    pub options: Option<RequestOptions>,
    pub body: String /* RouteBody<Body> */,
    pub supportsEffortUpdates: Option<String /* (request: LLMRequest) => boolean */>,
    pub toolUpdates: Option<ToolUpdateEncoding>,
    pub sanitizer: Option<LanguageModelSanitizerCompatibility>,
    pub with: String /* { */,
    pub patch: String /* RoutePatch<Body, Prepared> & { readonly compact: Next }, */,
    pub model: String /* <Options extends ProviderOptions = ProviderOptions>( */,
    pub input: String /* RouteMappedLanguageModelInput, */,
    pub prepareTransport: String /* ( */,
    pub request: String /* LLMRequest, */,
    pub streamPrepared: String /* ( */,
    pub prepared: String /* Prepared, */,
    pub runtime: String /* TransportRuntime, */,
}
pub type AnyRoute = String /* CompactionOperations | undefined> = Route<
  any,
  any,
  Compact
> */; // original: type AnyRoute = CompactionOperations | undefined> = Route<
  any,
  any,
  Compact
>
pub type RouteLanguageModelInput = String /* Omit<LanguageModel.Input, "provider" | "route"> */; // original: type RouteLanguageModelInput = Omit<LanguageModel.Input, "provider" | "route">
pub type RouteRoutedLanguageModelInput = String /* Omit<LanguageModel.Input, "route"> */; // original: type RouteRoutedLanguageModelInput = Omit<LanguageModel.Input, "route">
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RoutePatch {
    pub compact: Option<CompactionOperations>,
    pub id: Option<String>,
    pub provider: Option<String /* string | ProviderID */>,
    pub providerMetadataKey: Option<String>,
    pub transport: Option<String /* Transport<Body, Prepared, unknown> */>,
    pub endpoint: Option<String /* EndpointPatch<Body> */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TextOperations {
    pub compact: CompactMethod,
    pub stream: StreamMethod,
    pub generate: GenerateMethod,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StreamOptions {
    pub http: Option<HttpMiddleware>,
    pub webSocket: Option<WebSocketChannelExecutor>,
}
pub type StreamMethod = String; // original interface had only unsupported members
pub type GenerateMethod = String; // original interface had only unsupported members
pub type CompactOperation = String /* (
  request: LLMRequest,
  executor: RequestExecutor.Interface,
  options?: Pick<StreamOptions, "http">,
) => Effect.Effect<CompactionResponse, AIError> */; // original: type CompactOperation = (
  request: LLMRequest,
  executor: RequestExecutor.Interface,
  options?: Pick<StreamOptions, "http">,
) => Effect.Effect<CompactionResponse, AIError>
pub type TriggerCompactOperation = String /* (
  request: LLMRequest,
  executor: RequestExecutor.Interface,
  options: TriggerCompactOptions,
) => Effect.Effect<CompactionCheckpointResponse, AIError> */; // original: type TriggerCompactOperation = (
  request: LLMRequest,
  executor: RequestExecutor.Interface,
  options: TriggerCompactOptions,
) => Effect.Effect<CompactionCheckpointResponse, AIError>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CompactionOperations {
    pub endpoint: Option<CompactOperation>,
    pub trigger: Option<TriggerCompactOperation>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EndpointCompactOptions {
    pub mechanism: Option<String /* "endpoint" */>,
    pub webSocket: Option<()>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TriggerCompactOptions {
    pub mechanism: String /* "trigger" */,
}
pub type CompactionRequest = String /* LLMRequestInput & { readonly model: EndpointModel } */; // original: type CompactionRequest = LLMRequestInput & { readonly model: EndpointModel }
pub type CheckpointRequest = String /* LLMRequestInput & { readonly model: TriggerModel } */; // original: type CheckpointRequest = LLMRequestInput & { readonly model: TriggerModel }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CompactMethod {
    pub request: String /* LLMRequest & { readonly model: TriggerModel }, */,
    pub options: String /* TriggerCompactOptions, */,
}
// Original TypeScript signature (returns model is Model & TriggerModel
export function canCompact<Request extends).
pub fn canCompact(_model: Model, _options: String /* { readonly mechanism: "trigger" } */) {
    // readonly model: LanguageModel
}
// Original TypeScript signature (returns request is Request &).
pub fn canCompact(_request: Request, _options: String /* { readonly mechanism: "trigger" } */) {
    // readonly model: TriggerModel
}
// Original TypeScript signature (returns model is Model & EndpointModel
export function canCompact<Request extends).
pub fn canCompact(_model: Model, _options: String /* { readonly mechanism?: "endpoint" } */) {
    // readonly model: LanguageModel
}
// Original TypeScript signature (returns request is Request &).
pub fn canCompact(_request: Request, _options: String /* { readonly mechanism?: "endpoint" } */) {
    // readonly model: EndpointModel
}
pub fn canCompact(_target: String /* LanguageModel | { readonly model: LanguageModel } */, _options: String /* { readonly mechanism?: string } */) {
    // const model = target instanceof LanguageModel ? target : target.model
    //   if (options?.mechanism === "trigger") return model.route.compact?.trigger !== undefined
    //   if (options?.mechanism !== undefined && options.mechanism !== "endpoint") return false
    //   return model.route.compact?.endpoint !== undefined
}
pub const unsupportedCompaction_SOURCE: &str = r#"(model: LanguageModel, mechanism: string | undefined) => {
  if (mechanism !== undefined && mechanism !== "endpoint" && mechanism !== "trigger")
    return ProviderShared.invalidRequest(`Unknown compaction mechanism: ${mechanism}`)
  return ProviderShared.unsupportedOperation({
    operation: mechanism === "trigger" ? "compact.trigger" : "compact",
    provider: model.provider,
    route: model.route.id,
    message: `${model.provider}/${model.route.id} does not support ${mechanism === "trigger" ? "trigger" : "explicit"} compaction`,
  })
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MakeInput {
    pub compact: Option<CompactionOperations>,
    pub id: String,
    pub provider: Option<String /* string | ProviderID */>,
    pub providerMetadataKey: Option<String>,
    pub protocol: String /* Protocol<Body, Frame, Event, State> */,
    pub endpoint: String /* Endpoint.Definition<Body> */,
    pub framing: String /* Framing.Definition<Frame> */,
    pub headers: Option<String /* (input: { readonly request: LLMRequest }) => Record<string, string> */>,
    pub options: Option<RequestOptions>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MakeTransportInput {
    pub compact: Option<CompactionOperations>,
    pub id: String,
    pub provider: Option<String /* string | ProviderID */>,
    pub providerMetadataKey: Option<String>,
    pub protocol: String /* Protocol<Body, Frame, Event, State> */,
    pub endpoint: String /* Endpoint.Definition<Body> */,
    pub headers: Option<String /* (input: { readonly request: LLMRequest }) => Record<string, string> */>,
    pub transport: String /* Transport<Body, Prepared, Frame> */,
    pub options: Option<RequestOptions>,
}
// Original TypeScript signature (returns Route<Body, Prepared, Compact>
export function make<Body, Frame, Event, State, Compact extends CompactionOperations>(
  input: MakeInput<Body, Frame, Event, State> &).
pub fn make(_input: String /* MakeTransportInput<Body */, _Prepared: String, _Frame: String, _Event: String, _State______readonly_compact__Compact__: String) {
    // readonly compact: Compact
}
// Original TypeScript signature (returns Route<Body, HttpTransport.HttpPrepared<Frame>, Compact>
export function make<Body, Prepared, Frame, Event, State>(
  input: MakeTransportInput<Body, Prepared, Frame, Event, State>,
): Route<Body, Prepared>
/**
 * Build a `Route` by composing the four orthogonal pieces of a deployment:
 *
 * - `Protocol` — what is the API I'm speaking?
 * - `Endpoint` — where do I send the request?
 * - `Auth` — how do I authenticate it?
 * - `Framing` — how do I cut the response stream into protocol frames?
 *
 * Plus optional `headers` for cross-cutting deployment concerns (provider
 * version pins, per-deployment quirks).
 *
 * This is the canonical route constructor. If a new route does not fit
 * this four-axis model, add a purpose-built constructor rather than widening
 * the public surface preemptively.
 */
export function make<Body, Frame, Event, State>(
  input: MakeInput<Body, Frame, Event, State>,
): Route<Body, HttpTransport.HttpPrepared<Frame>>
export function make<Body, Prepared, Frame, Event, State>(
  input: MakeInput<Body, Frame, Event, State> | MakeTransportInput<Body, Prepared, Frame, Event, State>,
): Route<Body, Prepared> | Route<Body, HttpTransport.HttpPrepared<Frame>>).
pub fn make(_input: String /* MakeInput<Body */, _Frame: String, _Event: String, _State______readonly_compact__Compact__: String) {
    // if ("transport" in input) return makeFromTransport(input)
    //   const protocol = input.protocol
    //   return makeFromTransport({
    //     compact: input.compact,
    //     id: input.id,
    //     provider: input.provider,
    //     providerMetadataKey: input.providerMetadataKey,
    //     protocol,
    //     endpoint: input.endpoint,
    //     auth: input.auth,
    //     headers: input.headers,
    //     transport: HttpTransport.httpJson({ framing: input.framing }),
    //     options: input.options,
    //   })
}
// Original TypeScript signature (returns Route<Body, Prepared>
/**
 * Build a `Route` by composing the four orthogonal pieces of a deployment:
 *
 * - `Protocol` — what is the API I'm speaking?
 * - `Endpoint` — where do I send the request?
 * - `Auth` — how do I authenticate it?
 * - `Framing` — how do I cut the response stream into protocol frames?
 *
 * Plus optional `headers` for cross-cutting deployment concerns (provider
 * version pins, per-deployment quirks).
 *
 * This is the canonical route constructor. If a new route does not fit
 * this four-axis model, add a purpose-built constructor rather than widening
 * the public surface preemptively.
 */
export function make<Body, Frame, Event, State>(
  input: MakeInput<Body, Frame, Event, State>,
): Route<Body, HttpTransport.HttpPrepared<Frame>>
export function make<Body, Prepared, Frame, Event, State>(
  input: MakeInput<Body, Frame, Event, State> | MakeTransportInput<Body, Prepared, Frame, Event, State>,
): Route<Body, Prepared> | Route<Body, HttpTransport.HttpPrepared<Frame>>).
pub fn make(_input: String /* MakeTransportInput<Body */, _Prepared: String, _Frame: String, _Event: String, _State_: String) {
    // if ("transport" in input) return makeFromTransport(input)
    //   const protocol = input.protocol
    //   return makeFromTransport({
    //     compact: input.compact,
    //     id: input.id,
    //     provider: input.provider,
    //     providerMetadataKey: input.providerMetadataKey,
    //     protocol,
    //     endpoint: input.endpoint,
    //     auth: input.auth,
    //     headers: input.headers,
    //     transport: HttpTransport.httpJson({ framing: input.framing }),
    //     options: input.options,
    //   })
}
// Original TypeScript signature (returns Route<Body, HttpTransport.HttpPrepared<Frame>>
export function make<Body, Prepared, Frame, Event, State>(
  input: MakeInput<Body, Frame, Event, State> | MakeTransportInput<Body, Prepared, Frame, Event, State>,
): Route<Body, Prepared> | Route<Body, HttpTransport.HttpPrepared<Frame>>).
pub fn make(_input: String /* MakeInput<Body */, _Frame: String, _Event: String, _State_: String) {
    // if ("transport" in input) return makeFromTransport(input)
    //   const protocol = input.protocol
    //   return makeFromTransport({
    //     compact: input.compact,
    //     id: input.id,
    //     provider: input.provider,
    //     providerMetadataKey: input.providerMetadataKey,
    //     protocol,
    //     endpoint: input.endpoint,
    //     auth: input.auth,
    //     headers: input.headers,
    //     transport: HttpTransport.httpJson({ framing: input.framing }),
    //     options: input.options,
    //   })
}
// Original TypeScript signature (returns Route<Body, Prepared> | Route<Body, HttpTransport.HttpPrepared<Frame>>).
pub fn make(_input: String /* MakeInput<Body */, _Frame: String, _Event: String, _State____MakeTransportInput_Body: String, _Prepared: String, _Frame: String, _Event: String, _State_: String) {
    // if ("transport" in input) return makeFromTransport(input)
    //   const protocol = input.protocol
    //   return makeFromTransport({
    //     compact: input.compact,
    //     id: input.id,
    //     provider: input.provider,
    //     providerMetadataKey: input.providerMetadataKey,
    //     protocol,
    //     endpoint: input.endpoint,
    //     auth: input.auth,
    //     headers: input.headers,
    //     transport: HttpTransport.httpJson({ framing: input.framing }),
    //     options: input.options,
    //   })
}
pub const compileRequest_SOURCE: &str = r#"Effect.fn("LLM.compileRequest")(function* (request: LLMRequest) {
  const compiled = yield* compile(request)
  return {
    route: compiled.route.id,
    protocol: compiled.route.protocol,
    model: compiled.request.model,
    body: compiled.body,
    metadata: { transport: compiled.route.transport.id },
  }
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const generateWith_SOURCE: &str = r#"(stream: TextOperations["stream"]) =>
  Effect.fn("LLM.generate")(function* (request: LLMRequest, options?: StreamOptions) {
    let state = ResponseFold.empty()
    yield* stream(request, options).pipe(
      Stream.runForEach((event) => Effect.sync(() => (state = ResponseFold.reduce(state, event)))),
      Effect.mapError((error) => withPartial(error, ResponseFold.partial(state))),
    )
    if (state.finish) return ResponseFold.result(state.message, state.usage, state.finish)
    return yield* withPartial(
      incompleteStreamError(`${request.model.provider}/${request.model.route.id}`),
      ResponseFold.partial(state),
    )
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const textOperations_SOURCE: &str = r#"(executor: RequestExecutor.Interface): TextOperations => {
  const stream = streamRequestWith({ http: executor })
  function compact(
    request: LLMRequest & { readonly model: TriggerModel },
    options: TriggerCompactOptions,
  ): Effect.Effect<CompactionCheckpointResponse, AIError>
  function compact(
    request: LLMRequest & { readonly model: EndpointModel },
    options?: EndpointCompactOptions,
  ): Effect.Effect<CompactionResponse, AIError>
  function compact(request: LLMRequest, options?: EndpointCompactOptions | TriggerCompactOptions) {
    return Effect.suspend((): Effect.Effect<CompactionResponse | CompactionCheckpointResponse, AIError> => {
      if (options?.mechanism === "trigger" && canCompact(request, options))
        return request.model.route.compact.trigger(prepareRequest(request), executor, options)
      if ((options?.mechanism === undefined || options.mechanism === "endpoint") && canCompact(request))
        return request.model.route.compact.endpoint(prepareRequest(request), executor, options)
      return unsupportedCompaction(request.model, options?.mechanism)
    })
  }
  return {
    stream,
    generate: generateWith(stream),
    compact,
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Route_SOURCE: &str = r#"{ make }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Route registries intentionally erase body generics after construction.
// Normal call sites use `OpenAIChat.route`; callers only need body types
// when preparing a request with a protocol-specific type assertion.
// oxlint-disable-next-line typescript-eslint/no-explicit-any


type RouteMappedLanguageModelInput = RouteLanguageModelInput | RouteRoutedLanguageModelInput

const makeRouteLanguageModel = <Options extends ProviderOptions, Compact extends CompactionOperations | undefined>(
  route: AnyRoute<Compact>,
  mapped: RouteMappedLanguageModelInput,
) => {
  const provider = route.provider ?? ("provider" in mapped ? mapped.provider : undefined)
  if (!provider) throw new Error(`Route.model(${route.id}) requires a provider`)
  if (!route.endpoint.baseURL)
    throw new ProviderConfigurationError({
      provider: ProviderID.make(provider),
      message: `Route.model(${route.id}) requires an endpoint baseURL — configure it on the route first`,
    })
  return LanguageModel.make<Options, Compact>({
    ...mapped,
    provider,
    route,
  })
}

/** Text operations over a request executor; the `AI` service exposes them beside its media groups. */








/** Protocol capabilities, not deployment/model eligibility. */






type EndpointModel = LanguageModel<ProviderOptions, { readonly endpoint: CompactOperation }>
type TriggerModel = LanguageModel<ProviderOptions, { readonly trigger: TriggerCompactOperation }>

/** A text request whose model supports explicit compaction. */
/** A text request whose model supports trigger compaction checkpoints. */


/** Whether a model, or a text request's model, supports compaction through the given mechanism. */
messages === request.messages ? request : { ...request, messages }
  const options = normalized.model.options
  const http = mergeTransport(options, normalized).http
  return {
    ...normalized,
    ...mergeGeneration(options, normalized),
    providerOptions: mergeProviderOptions(options?.providerOptions, normalized.providerOptions),
    // Only a request carries `fetch`; the merge keeps the settings models and routes share.
    http: normalized.http?.fetch === undefined ? http : { ...http, fetch: normalized.http.fetch },
  }
}





const streamError = (route: string, message: string, cause: Cause.Cause<unknown>) => {
  const failed = cause.reasons.find(Cause.isFailReason)?.error
  if (failed instanceof AIError) return failed
  return ProviderShared.eventError(route, message, undefined, cause)
}

const incompleteStreamError = (route: string) =>
  new AIError({
    reason: new InvalidProviderOutputError({
      message: "The provider response ended unexpectedly.",
      classification: "incomplete-stream",
      route,
    }),
  })

const requireTerminalEvent = (route: string) => (events: Stream.Stream<StreamEvent, AIError>) =>
  Stream.suspend(() => {
    let terminal = false
    return events.pipe(
      Stream.mapEffect((event) => {
        // Raw events carry provider frames that may trail the terminal event.
        if (terminal && event.type !== "raw")
          return Effect.fail(
            ProviderShared.eventError(route, `Provider emitted ${event.type} after the terminal event`),
          )
        if (event.type === "finish") terminal = true
        return Effect.succeed(event)
      }),
      Stream.onEnd(Effect.suspend(() => (terminal ? Effect.void : Effect.fail(incompleteStreamError(route))))),
    )
  })

const decodeJsonOption = Schema.decodeUnknownOption(ProviderShared.Json)

// JSON text frames are parsed; non-JSON sentinels such as `[DONE]` stay strings.
const rawFrame = (frame: unknown) =>
  typeof frame === "string" ? Option.getOrElse(decodeJsonOption(frame), () => frame) : frame

// Transports may interleave their own marker objects with provider frames, e.g. Gemini's continuation boundary.
const isProviderFrame = (frame: unknown) =>
  typeof frame !== "object" ||
  frame === null ||
  Array.isArray(frame) ||
  Object.getPrototypeOf(frame) === Object.prototype

function makeFromTransport<Body, Prepared, Frame, Event, State>(
  input: MakeTransportInput<Body, Prepared, Frame, Event, State>,
): Route<Body, Prepared> {
  const protocol = input.protocol
  const decodeEventEffect = Schema.decodeUnknownEffect(protocol.stream.event)
  const decodeEvent = (route: string) => (frame: Frame) =>
    decodeEventEffect(frame).pipe(
      Effect.mapError((cause) =>
        ProviderShared.eventError(
          input.id,
          `Invalid ${route} stream event`,
          typeof frame === "string" ? frame : ProviderShared.encodeJson(frame),
          cause,
        ),
      ),
    )

  type BuiltRouteInput = MakeTransportInput<Body, Prepared, Frame, Event, State>

  const build = (routeInput: BuiltRouteInput): Route<Body, Prepared> => {
    const route: Route<Body, Prepared> = {
      compact: routeInput.compact,
      id: routeInput.id,
      provider: routeInput.provider === undefined ? undefined : ProviderID.make(routeInput.provider),
      providerMetadataKey: routeInput.providerMetadataKey,
      protocol: protocol.id,
      endpoint: routeInput.endpoint,
      auth: routeInput.auth ?? Auth.none,
      headers: routeInput.headers,
      transport: routeInput.transport,
      options: routeInput.options,
      body: protocol.body,
      supportsEffortUpdates: protocol.supportsEffortUpdates,
      toolUpdates: protocol.toolUpdates,
      sanitizer: protocol.sanitizer,
      with: (patch: RoutePatch<Body, Prepared>) => {
        const { compact, id, provider, providerMetadataKey, auth, transport, endpoint, ...options } = patch
        return build({
          ...routeInput,
          compact: "compact" in patch ? compact : routeInput.compact,
          id: id ?? routeInput.id,
          provider: provider ?? routeInput.provider,
          providerMetadataKey:
            providerMetadataKey ??
            (provider !== undefined && provider !== routeInput.provider ? provider : routeInput.providerMetadataKey),
          auth: auth ?"#;

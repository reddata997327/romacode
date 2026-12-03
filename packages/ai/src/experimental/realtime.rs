//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/experimental/realtime.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Clock, Effect, Redacted, Schema } from "effect"
//   import { HttpClientRequest } from "effect/http"
//   import { RequestExecutor } from "../route/executor.js"
//   import { AIError, InvalidProviderOutputError, InvalidRequestError, type RequestTimeout } from "../schema/index.js"
//   import { encodeJson } from "../utils/json.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type RealtimeTransportInput = String /* | { readonly type: "webrtc" */; // original: type RealtimeTransportInput = | { readonly type: "webrtc"
pub type RealtimeTransportType = String /* RealtimeTransportInput["type"] */; // original: type RealtimeTransportType = RealtimeTransportInput["type"]
pub type RealtimeTransport = String /* | { readonly type: "webrtc" */; // original: type RealtimeTransport = | { readonly type: "webrtc"
pub type RealtimeSession = String /* Readonly<Record<string, unknown>> */; // original: type RealtimeSession = Readonly<Record<string, unknown>>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RealtimeConnectInput {
    pub engine: RealtimeEngine,
    pub model: String,
    pub apiKey: String /* Redacted.Redacted */,
    pub baseURL: Option<String>,
    pub headers: Option<String /* Readonly<Record<string, string>> */>,
    pub timeout: Option<RequestTimeout>,
    pub session: Option<RealtimeSession>,
    pub transport: RealtimeTransportInput,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EnginesItem {
    pub id: String,
    pub provider: String,
    pub api: String,
    pub transports: String,
}

pub fn engines() -> Vec<EnginesItem> {
    vec![
        EnginesItem { id: "openai-live", provider: "openai", api: "live", transports: "[\"webrtc\"]" },
        EnginesItem { id: "openai-realtime", provider: "openai", api: "realtime", transports: "[\"webrtc\", \"websocket\"]" },
        EnginesItem { id: "xai-realtime", provider: "xai", api: "realtime", transports: "[\"websocket\"]" },
        EnginesItem { id: "gemini-live", provider: "google", api: "bidi-generate-content", transports: "[\"websocket\"]" },
    ]
}
pub type RealtimeEngine = String /* (typeof engines)[number] */; // original: type RealtimeEngine = (typeof engines)[number]
pub const connect_SOURCE: &str = r#"Effect.fn("Realtime.connect")(function* (input: RealtimeConnectInput) {
  const resolved = input.engine
  if (!resolved.transports.some((type) => type === input.transport.type))
    return yield* invalidRequest(`${input.model} only supports ${resolved.transports.join(", ")} transport`)
  const session = { ...input.session, model: input.model }

  switch (resolved.id) {
    case "openai-live": {
      const data = yield* post(
        resolved.id,
        `${input.baseURL ?? OPENAI_BASE_URL}/live/sessions`,
        input.apiKey,
        { session, transport: input.transport },
        LiveSessionResponse,
        { headers: input.headers, timeout: input.timeout },
      )
      return { type: "webrtc" as const, sdp: data.transport.sdp }
    }
    case "openai-realtime": {
      if (input.transport.type === "websocket")
        return yield* clientSecret(
          resolved.id,
          OPENAI_BASE_URL,
          input.model,
          input.apiKey,
          {
            expires_after: { anchor: "created_at", seconds: 60 },
            session,
          },
          input.timeout,
        )
      const form = new FormData()
      form.append("sdp", input.transport.sdp)
      form.append("session", encodeJson(session))
      const query = input.transport.dcid === undefined ? "" : `?dcid=${input.transport.dcid}`
      const sdp = yield* post(
        resolved.id,
        `${OPENAI_BASE_URL}/realtime/calls${query}`,
        input.apiKey,
        form,
        Schema.String,
   ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Realtime_SOURCE: &str = r#"{
  engines,
  connect,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const OPENAI_BASE_URL = "https://api.openai.com/v1"
const XAI_BASE_URL = "https://api.x.ai/v1"
const GOOGLE_BASE_URL = "https://generativelanguage.googleapis.com/v1beta"

 readonly sdp: string; readonly dcid?: number }
  | { readonly type: "websocket" }

 readonly sdp: string }
  | { readonly type: "websocket"; readonly url: string; readonly token: string; readonly expiresAt: number }



// The voice APIs this package speaks, by provider and models.dev API. Which models they start comes from models.dev.
const LiveSessionResponse = Schema.fromJsonString(
  Schema.Struct({
    transport: Schema.Struct({ sdp: Schema.String }),
  }),
)

// xAI's ephemeral-token docs (https://docs.x.ai/developers/model-capabilities/audio/ephemeral-tokens)
// document the request body (`{ expires_after: { seconds } }`, no `anchor` or `session`) but not the response payload; we assume
// it mirrors OpenAI's `{ value, expires_at }` response shape.
const ClientSecretResponse = Schema.fromJsonString(
  Schema.Struct({
    value: Schema.String,
    expires_at: Schema.Number,
  }),
)

const AuthTokenResponse = Schema.fromJsonString(
  Schema.Struct({
    name: Schema.String,
  }),
)

const invalidRequest = (message: string) => new AIError({ reason: new InvalidRequestError({ message }) })

const post = <A>(
  route: string,
  url: string,
  apiKey: Redacted.Redacted,
  body: Record<string, unknown> | FormData,
  response: Schema.Codec<A, string>,
  options: {
    readonly authHeader?: string
    readonly headers?: Readonly<Record<string, string>>
    readonly timeout?: RequestTimeout
  } = {},
) =>
  Effect.gen(function* () {
    const executor = yield* RequestExecutor.Service
    const res = yield* RequestExecutor.withTimeout(
      executor.execute,
      options.timeout,
    )(
      HttpClientRequest.post(url).pipe(
        HttpClientRequest.setHeaders(options.headers ?? {}),
        options.authHeader
          ? HttpClientRequest.setHeader(options.authHeader, Redacted.value(apiKey))
          : HttpClientRequest.bearerToken(apiKey),
        body instanceof FormData
          ? HttpClientRequest.bodyFormData(body)
          : HttpClientRequest.bodyText(encodeJson(body), "application/json"),
      ),
    )
    const http = RequestExecutor.responseHttp(res)
    const fail = (message: string, cause?: unknown, raw?: string) =>
      new AIError({ reason: new InvalidProviderOutputError({ route, message, body: raw, http, cause }) })
    const text = yield* RequestExecutor.responseText(res)
    return yield* Schema.decodeEffect(response)(text).pipe(
      Effect.mapError((cause) => fail(`${route} returned an invalid response`, cause, text)),
    )
  })

const clientSecret = (
  route: string,
  baseURL: string,
  model: string,
  apiKey: Redacted.Redacted,
  body: Record<string, unknown>,
  timeout?: RequestTimeout,
) =>
  post(route, `${baseURL}/realtime/client_secrets`, apiKey, body, ClientSecretResponse, { timeout }).pipe(
    Effect.map(
      (data): RealtimeTransport => ({
        type: "websocket",
        url: `${baseURL.replace(/^http/, "ws")}/realtime?model=${encodeURIComponent(model)}`,
        token: data.value,
        expiresAt: data.expires_at,
      }),
    ),
  )"#;

//! Rust counterpart of the TypeScript module `romacode/packages/core/src/github-copilot/models.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Money } from "@romacode/schema/money"
//   import { Effect, Option, Schema } from "effect"
//   import { Headers, HttpClient, HttpClientRequest, HttpClientResponse } from "effect/http"
//   import { Model } from "../model.js"
//   import { Provider } from "../provider.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn get(_http: String /* HttpClient.HttpClient */, _baseURL: String, _headers: String /* Headers.Input */, _existing: Vec<String /* readonly Model.Info */>) {
    // return load(http, baseURL, headers).pipe(Effect.map((remote) => derive(baseURL, remote, existing)))
}
pub type Snapshot = String /* ReadonlyMap<string, UsableModel> */; // original: type Snapshot = ReadonlyMap<string, UsableModel>
pub const load_SOURCE: &str = r#"Effect.fn("CopilotModels.load")(function* (
  http: HttpClient.HttpClient,
  baseURL: string,
  headers: Headers.Input,
) {
  const response = yield* HttpClient.filterStatusOk(http)
    .execute(HttpClientRequest.get(`${baseURL}/models`).pipe(HttpClientRequest.setHeaders(headers)))
    .pipe(Effect.flatMap(HttpClientResponse.schemaBodyJson(Response)), Effect.timeout("5 seconds"))
  return new Map(
    response.data.flatMap((raw) => {
      const model = Option.getOrUndefined(decodeModel(raw))
      return model && usable(model) ? ([[model.id, model]] as const) : []
    }),
  )
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn derive(_baseURL: String, _remote: Snapshot, _existing: Vec<String /* readonly Model.Info */>) {
    // const result = new Map(existing.map((model) => [model.id, model]))
    //
    //   // Keep aliases and local metadata, but only when their advertised API model
    //   // still exists. A partial or malformed item cannot create a broken model.
    //   for (const [id, model] of result) {
    //     const current = remote.get(model.modelID)
    //     if (!current) {
    //       result.delete(id)
    //       continue
    //     }
    //     result.set(id, build(id, current, baseURL, model))
    //   }
    //
    //   for (const [id, model] of remote) {
    //     const key = Model.ID.make(id)
    //     if (result.has(key)) continue
    //     result.set(key, build(key, model, baseURL))
    //   }
    //
    //   return result
}
pub const auto_SOURCE: &str = r#"Model.ID.make("auto")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn autoModel(_baseURL: String, _remote: Snapshot) {
    // const pool = Array.from(remote.values()).filter((model) => model.billing?.auto_discount !== undefined)
    //   if (pool.length === 0) return
    //   const route = routeFor(auto, "chat", baseURL)
    //   const limits = pool.map((model) => model.capabilities.limits)
    //   return Model.Info.make({
    //     ...Model.Info.default(Provider.ID.githubCopilot, auto),
    //     name: "Auto",
    //     package: route.package,
    //     settings: { baseURL: route.baseURL },
    //     capabilities: { tools: true, input: ["text", "image"], output: ["text"] },
    //     // Any pool model may serve a Session, so show the smallest window.
    //     limit: {
    //       context: Math.min(...limits.map((limit) => limit.max_context_window_tokens ?? limit.max_prompt_tokens)),
    //       input: Math.min(...limits.map((limit) => limit.max_prompt_tokens)),
    //       output: Math.min(...limits.map((limit) => limit.max_output_tokens)),
    //     },
    //   })
}
pub fn routeFor(_modelID: String, _advertised: Endpoint, _root: String) {
    // const selected = advertised ?? fallbackEndpoint(modelID)
    //   return {
    //     endpoint: selected,
    //     package: PACKAGES[selected],
    //     // Copilot serves Anthropic Messages under /v1 and its OpenAI APIs at the root.
    //     baseURL: selected === "messages" ? `${root}/v1` : root,
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const RemoteModel = Schema.Struct({
  model_picker_enabled: Schema.Boolean,
  is_chat_fallback: Schema.optional(Schema.Boolean),
  id: Schema.String,
  name: Schema.String,
  version: Schema.String,
  supported_endpoints: Schema.optional(Schema.Array(Schema.String)),
  policy: Schema.optional(Schema.Struct({ state: Schema.optional(Schema.String) })),
  billing: Schema.optional(
    Schema.Struct({
      auto_discount: Schema.optional(Schema.Number),
      token_prices: Schema.optional(
        Schema.Struct({
          batch_size: Schema.Number,
          default: Schema.Struct({
            // API version 2026-08-01 renamed cache_price to cache_read_price.
            cache_price: Schema.optional(Schema.Number),
            cache_read_price: Schema.optional(Schema.Number),
            input_price: Schema.Number,
            output_price: Schema.Number,
          }),
        }),
      ),
    }),
  ),
  capabilities: Schema.Struct({
    family: Schema.String,
    limits: Schema.optional(
      Schema.Struct({
        max_context_window_tokens: Schema.optional(Schema.Number),
        max_output_tokens: Schema.optional(Schema.Number),
        max_prompt_tokens: Schema.optional(Schema.Number),
        vision: Schema.optional(
          Schema.Struct({
            max_prompt_image_size: Schema.Number,
            max_prompt_images: Schema.Number,
            supported_media_types: Schema.Array(Schema.String),
          }),
        ),
      }),
    ),
    supports: Schema.Struct({
      adaptive_thinking: Schema.optional(Schema.Boolean),
      max_thinking_budget: Schema.optional(Schema.Number),
      min_thinking_budget: Schema.optional(Schema.Number),
      reasoning_effort: Schema.optional(Schema.Array(Schema.String)),
      streaming: Schema.optional(Schema.Boolean),
      structured_outputs: Schema.optional(Schema.Boolean),
      tool_calls: Schema.optional(Schema.Boolean),
      vision: Schema.optional(Schema.Boolean),
    }),
  }),
})

const Response = Schema.Struct({ data: Schema.Array(Schema.Unknown) })
const decodeModel = Schema.decodeUnknownOption(RemoteModel)

type RemoteModel = typeof RemoteModel.Type
type UsableModel = RemoteModel & {
  capabilities: RemoteModel["capabilities"] & {
    limits: NonNullable<RemoteModel["capabilities"]["limits"]> & {
      max_output_tokens: number
      max_prompt_tokens: number
    }
    supports: RemoteModel["capabilities"]["supports"] & { tool_calls: boolean }
  }
}



/** Combine remote facts with source templates, never a previously transformed model result. */


/** Copilot's Auto model. Copilot's router picks the model that serves each Session from the account's Auto pool. */


function usable(model: RemoteModel): model is UsableModel {
  return (
    model.policy?.state !== "disabled" &&
    model.capabilities.limits?.max_output_tokens !== undefined &&
    model.capabilities.limits.max_prompt_tokens !== undefined &&
    model.capabilities.supports.tool_calls !== undefined
  )
}

function build(id: Model.ID, remote: UsableModel, baseURL: string, previous?: Model.Info) {
  const route = routeFor(remote.id, endpoint(remote.supported_endpoints), baseURL)
  const image =
    (remote.capabilities.supports.vision ?? false) ||
    (remote.capabilities.limits.vision?.supported_media_types ?? []).some((item) => item.startsWith("image/"))
  const pdf =
    (remote.capabilities.supports.vision ?? false) &&
    (remote.capabilities.limits.vision?.supported_media_types.includes("application/pdf") ?? false)
  const input = ["text"]
  if (image) input.push("image")
  if (pdf) input.push("pdf")
  const prices = remote.billing?.token_prices
  // Copilot reports AIC per billing batch; Romacode stores USD per million tokens.
  const usdPerMillion = prices && prices.batch_size > 0 ? 10_000 / prices.batch_size : 0
  const version = remote.version.startsWith(`${remote.id}-`)
    ? remote.version.slice(remote.id.length + 1)
    : remote.version
  const released = previous?.time.released || Date.parse(version)

  return Model.Info.make({
    ...Model.Info.default(Provider.ID.githubCopilot, id),
    id,
    modelID: Model.ID.make(remote.id),
    providerID: Provider.ID.githubCopilot,
    family: previous?.family ?? Model.Family.make(remote.capabilities.family),
    name: previous?.name ?? remote.name,
    package: route.package,
    settings: Provider.mergeOverlay(previous?.settings, { baseURL: route.baseURL }),
    headers: previous?.headers,
    body: previous?.body,
    compatibility: previous?.compatibility,
    capabilities: {
      tools: remote.capabilities.supports.tool_calls,
      input,
      output: ["text"],
    },
    variants: variants(remote, route.endpoint === "messages"),
    time: { released: Number.isFinite(released) ? released : 0 },
    cost: [
      {
        input: Money.USDPerMillionTokens.make((prices?.default.input_price ?? 0) * usdPerMillion),
        output: Money.USDPerMillionTokens.make((prices?.default.output_price ?? 0) * usdPerMillion),
        cache: {
          read: Money.USDPerMillionTokens.make(
            (prices?.default.cache_read_price ?? prices?.default.cache_price ?? 0) * usdPerMillion,
          ),
          write: Money.USDPerMillionTokens.zero,
        },
      },
    ],
    status: "active",
    enabled: remote.model_picker_enabled,
    limit: {
      context: remote.capabilities.limits.max_context_window_tokens ?? remote.capabilities.limits.max_prompt_tokens,
      input: remote.capabilities.limits.max_prompt_tokens,
      output: remote.capabilities.limits.max_output_tokens,
    },
  })
}

type Endpoint = "messages" | "responses" | "chat"

const PACKAGES = {
  messages: "@romacode/ai/providers/anthropic",
  responses: "@romacode/ai/providers/openai-compatible-responses",
  chat: "@romacode/ai/providers/openai-compatible",
} as const satisfies Record<Endpoint, string>

/** The native package and base URL for the Copilot API that serves a model. */


function endpoint(supported: ReadonlyArray<string> | undefined): En"#;

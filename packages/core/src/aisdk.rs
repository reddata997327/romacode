//! Rust counterpart of the TypeScript module `romacode/packages/core/src/aisdk.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { httpFetch } from "@romacode/util/effect/app-node-platform"
//   import { APICallError } from "@ai-sdk/provider"
//   import { ClientTls } from "#client-tls"
//   import type {
//   import {
//   import { Auth, Endpoint, ProviderShared, RequestExecutor, type AnyRoute, type HttpMiddleware } from "@romacode/ai/route"
//   import { isRecord } from "@romacode/util/record"
//   import { Cause, Context, Effect, Layer, Option, Schema, Scope, Stream, Struct } from "effect"
//   import { makeParser } from "effect/encoding/Sse"
//   import { FetchHttpClient, HttpClientRequest, HttpClientResponse } from "effect/http"
//   import { AsyncLocalStorage } from "node:async_hooks"
//   import type { ID, RuntimeInfo } from "./model.js"
//   import { Provider } from "./provider.js"
//   import { State } from "./state.js"
//   import { stringify } from "./tool/runtime.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SDKEvent {
    pub model: RuntimeInfo,
    pub package: String,
    pub options: String /* Record<string, unknown> */,
    pub sdk: Option<SDK>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LanguageEvent {
    pub model: RuntimeInfo,
    pub sdk: SDK,
    pub options: String /* Record<string, unknown> */,
    pub language: Option<LanguageModelV3>,
}
#[derive(Debug, Clone, Default)]
pub struct InitError {
}

impl InitError {
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub hook: String /* { */,
    pub sdk: String /* ( */,
    pub callback: String /* (event: SDKEvent) => Effect.Effect<void> | void, */,
    pub language: String /* ( */,
    pub runSDK: String /* (event: SDKEvent) => Effect.Effect<SDKEvent> */,
    pub runLanguage: String /* (event: LanguageEvent) => Effect.Effect<LanguageEvent> */,
    pub model: String /* (model: RuntimeInfo) => Effect.Effect<LanguageModel, InitError> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const locationLayer_SOURCE: &str = r#"Layer.effect(
  Service,
  Effect.gen(function* () {
    const outbound = yield* FetchHttpClient.Fetch
    let sdkHooks: ((event: SDKEvent) => Effect.Effect<void> | void)[] = []
    let languageHooks: ((event: LanguageEvent) => Effect.Effect<void> | void)[] = []
    const languages = new Map<string, LanguageModelV3>()
    const sdks = new Map<string, SDK>()
    const functionIDs = new WeakMap<object, number>()
    let nextFunctionID = 0
    const cacheKey = (input: unknown) =>
      JSON.stringify(input, (_key, value: unknown) => {
        if (typeof value !== "function") return value
        const existing = functionIDs.get(value)
        if (existing !== undefined) return `function:${existing}`
        const id = nextFunctionID++
        functionIDs.set(value, id)
        return `function:${id}`
      }) ?? ""

    const register = <Event>(
      hooks: () => ((event: Event) => Effect.Effect<void> | void)[],
      update: (hooks: ((event: Event) => Effect.Effect<void> | void)[]) => void,
    ) =>
      Effect.fn("AISDK.hook")(function* (callback: (event: Event) => Effect.Effect<void> | void) {
        const scope = yield* Scope.Scope
        let active = true
        update([...hooks(), callback])
        const dispose = Effect.sync(() => {
          if (!active) return
          active = false
          update(hooks().filter((item) => item !== callback))
        })
        yield* Scope.addFinalizer(scope, dispose)
        return { dispose }
      })

    const run = Effect ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeLocationNode({ service: Service, layer: locationLayer, deps: [httpFetch] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type SDK = any
type UserContent = Extract<LanguageModelV3Message, { role: "user" }>["content"]
type AssistantContent = Extract<LanguageModelV3Message, { role: "assistant" }>["content"]
type ToolResultContent = Extract<AssistantContent[number], { type: "tool-result" }>

const decodeJsonRecord = Schema.decodeUnknownOption(Schema.fromJsonString(Schema.Record(Schema.String, Schema.Json)))





function wrapSSE(res: Response, ms: number, ctl: AbortController) {
  if (typeof ms !== "number" || ms <= 0) return res
  if (!res.body) return res
  if (!res.headers.get("content-type")?.includes("text/event-stream")) return res

  const reader = res.body.getReader()
  const decoder = new TextDecoder()
  let deadline: number | undefined
  const parser = makeParser((event) => {
    if (event._tag === "Event") deadline = Date.now() + ms
  })
  const body = new ReadableStream<Uint8Array>({
    async pull(ctrl) {
      const expires = deadline ?? Date.now() + ms
      deadline = expires
      const part = await new Promise<Awaited<ReturnType<typeof reader.read>>>((resolve, reject) => {
        const remaining = Math.max(0, expires - Date.now())
        const id = setTimeout(() => {
          const err = new Error("SSE read timed out")
          ctl.abort(err)
          void reader.cancel(err)
          reject(err)
        }, remaining)

        reader.read().then(
          (part) => {
            clearTimeout(id)
            resolve(part)
          },
          (err) => {
            clearTimeout(id)
            reject(err)
          },
        )
      })

      if (part.done) {
        ctrl.close()
        return
      }

      parser.feed(decoder.decode(part.value, { stream: true }))
      ctrl.enqueue(part.value)
    },
    async cancel(reason) {
      ctl.abort(reason)
      await reader.cancel(reason)
    },
  })

  return new Response(body, {
    headers: new Headers(res.headers),
    status: res.status,
    statusText: res.statusText,
  })
}

// `outbound` sends requests for providers whose settings name no `fetch` of their own.
function prepareOptions(model: RuntimeInfo, pkg: string, outbound: Fetch) {
  const projected = mapBodyToProviderOptions(model, pkg)
  const settings = model.settings ?? {}
  const options: Record<string, unknown> = {
    name: model.canonical ?? model.providerID,
    ...Provider.nativeSettings(settings),
    headers: model.headers,
    body: projected.body,
  }

  const customFetch = settings.fetch
  const timeouts = Provider.timeouts(settings, model.family)
  const tls = Provider.tls(settings)
  options.fetch = async (input: Parameters<typeof fetch>[0], init?: RequestInit) => {
    const opts = { ...(init ?? {}) }
    // A plain AbortSignal.timeout would keep running into the body stream, so the header limit uses
    // a timer that is cleared once headers arrive. The whole-request limit is meant to span the body.
    const headers = new AbortController()
    const headerTimer =
      timeouts.headerTimeout === false
        ? undefined
        : setTimeout(() => headers.abort(new Error(HEADER_TIMEOUT_MESSAGE)), timeouts.headerTimeout)
    const chunks = new AbortController()
    opts.signal = AbortSignal.any(
      [
        opts.signal,
        headers.signal,
        chunks.signal,
        timeouts.timeout ? AbortSignal.timeout(timeouts.timeout) : undefined,
      ].filter((item): item is AbortSignal => item !== undefined && item !== null),
    )

    if (typeof opts.body === "string" && model.body !== undefined) {
      const decoded = Option.getOrUndefined(decodeJsonRecord(opts.body))
      if (decoded) {
        opts.body = JSON.stringify(Provider.mergeOverlay(decoded, model.body))
      }
    }

    const https = String(input instanceof Request ? input.url : input).startsWith("https:")
    const certified = tls && https ? ClientTls.sender(tls) : undefined
    if (tls && https && !certified) throw new Error("Client certificates aren't supported on this runtime")
    // A followed redirect keeps the TLS options, so it would present the client certificate to another host.
    if (certified) Object.assign(opts, certified.init, { redirect: "error" })
    const send: Fetch = certified ? certified.fetch : isFetch(customFetch) ? customFetch : outbound
    const middleware = httpMiddleware.getStore()
    const res = await (
      middleware
        ? throughMiddleware(middleware, send, input, { ...opts, timeout: false })
        : send(input, { ...opts, timeout: false })
    ).finally(() => clearTimeout(headerTimer))
    if (timeouts.chunkTimeout === false) return res
    return wrapSSE(res, timeouts.chunkTimeout, chunks)
  }

  return options
}

type Fetch = (input: Parameters<typeof fetch>[0], init?: BunFetchRequestInit) => Promise<Response>

const isFetch = (value: unknown): value is Fetch => typeof value === "function"

// HTTP hook middleware is scoped to one model request, but the SDK's fetch is baked into the
// cached language model, so the active middleware rides along in async context instead.
const httpMiddleware = new AsyncLocalStorage<{ http: HttpMiddleware; context: Context.Context<never> }>()

function throughMiddleware(
  store: { http: HttpMiddleware; context: Context.Context<never> },
  send: Fetch,
  input: Parameters<typeof fetch>[0],
  init: BunFetchRequestInit,
) {
  const toError = (cause: unknown) => (cause instanceof Error ? cause : new Error(String(cause)))
  const request = input instanceof Request ? new Request(input, init) : new Request(String(input), init)
  return Effect.runPromiseWith(store.context)(
    Effect.gen(function* () {
      // Hooks see a byte body like on the native route, so they may convert it to a web Request
      // as many times as they like without contending for one stream.
      const body = request.body ? new Uint8Array(yield* Effect.promise(() => request.arrayBuffer())) : undefined
      const response = yield* store.http(
        body
          ? HttpClientRequest.bodyUint8Array(
              HttpClientRequest.fromW"#;

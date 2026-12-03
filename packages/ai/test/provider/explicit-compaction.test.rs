//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/explicit-compaction.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { Effect, Schema } from "effect"
//   import { AI, ai, Message, ToolDefinition } from "../../src/effect.js"
//   import { Route } from "../../src/route/client.js"
//   import { Auth } from "../../src/route/auth.js"
//   import { Endpoint } from "../../src/route/endpoint.js"
//   import { OpenAIResponses } from "../../src/protocols/openai-responses.js"
//   import { OpenAI, Azure, XAI, Anthropic, OpenAICompatibleResponses } from "../../src/providers/index.js"
//   import { testEffect } from "../lib/effect.js"
//   import { dynamicResponse, fixedResponse } from "../lib/http.js"
//   import { sseEvents } from "../lib/sse.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const checkpoint = { type: "compaction", id: "cmp_1", encrypted_content: "opaque" }
const retained = {
  type: "message",
  role: "user",
  id: "msg_1",
  status: "completed",
  content: [{ type: "input_text", text: "retained" }],
}
const output = [retained, checkpoint]

testEffect(
  dynamicResponse(({ request, text, respond }) =>
    Effect.sync(() => {
      expect(request.headers["x-deployment"]).toBe("fixture")
      expect(request.headers["x-override"]).toBe("request")
      expect(request.headers["x-default"]).toBe("configured")
      expect(request.headers.authorization).toBe("Bearer test")
      expect(new URL(request.url).searchParams.get("api-version")).toBe("fixture")
      expect(new URL(request.url).searchParams.get("trace")).toBe("request")
      if (new URL(request.url).pathname.endsWith("/compact")) {
        expect(JSON.parse(text)).toEqual({
          model: "overlaid",
          input: [
            { type: "message", role: "developer", content: "system instructions" },
            { type: "message", role: "user", content: [{ type: "input_text", text: "hello" }] },
          ],
          instructions: "request instructions",
          previous_response_id: "resp_previous",
        })
        return respond(JSON.stringify({ object: "response.compaction", output }))
      }
      return respond(sseEvents({ type: "response.completed", response: { id: "resp_1" } }))
    }),
  ),
).effect("generation and compaction share deployment headers, defaults, auth, query, and middleware", () =>
  Effect.gen(function* () {
    const headers: string[] = []
    const middleware: string[] = []
    const route = Route.make({
      id: "compaction-headers",
      provider: "openai",
      protocol: OpenAIResponses.protocol,
      compact: OpenAIResponses.route.compact,
      transport: OpenAIResponses.httpTransport,
      endpoint: Endpoint.path(({ body }) => `/${body.model}/responses`, {
        baseURL: "https://example.com",
        query: { "api-version": "fixture" },
      }),
      auth: Auth.bearer("test"),
      headers: ({ request }) => {
        expect(request.providerOptions?.store).toBe(false)
        headers.push(String(request.model.id))
        return { "x-deployment": "fixture", "x-override": "route" }
      },
      options: {
        providerOptions: { store: false },
        http: {
          headers: { "x-default": "configured", "x-override": "configured" },
          body: { instructions: "default instructions" },
        },
      },
    })
    const request = ai.request({
      model: route.model({ id: "fixture" }),
      prompt: "hello",
      system: "system instructions",
      http: {
        headers: { "x-override": "request" },
        query: { trace: "request" },
        body: {
          model: "overlaid",
          instructions: "request instructions",
          previous_response_id: "resp_previous",
          store: false,
          stream: true,
        },
      },
    })
    const options: Parameters<typeof ai.compact>[1] = {
      http: (request, next) => {
        middleware.push(new URL(request.url).pathname)
        return next(request)
      },
    }
    yield* AI.generate(request, options)
    yield* ai.compact(request, options)
    expect(headers).toEqual(["fixture", "fixture"])
    expect(middleware).toEqual(["/fixture/responses", "/fixture/responses/compact"])
  }),
)

for (const model of [
  OpenAI.configure({ apiKey: "test" }).responses("fixture"),
  Azure.configure({ apiKey: "test", resourceName: "test" }).responses("fixture"),
  XAI.configure({ apiKey: "test" }).responses("fixture"),
]) {
  const item = {
    type: model.provider === "xai" ? "x_search_call" : "computer_call",
    id: "hosted_1",
    status: "completed",
  }
  testEffect(
    dynamicResponse(({ request, text, respond }) =>
      Effect.sync(() => {
        expect(new URL(request.url).pathname).toEndWith("/responses/compact")
        expect(JSON.parse(text)).toEqual({
          model: "fixture",
          input: [{ type: "message", role: "developer", content: "Keep the context" }, item],
          include: ["reasoning.encrypted_content"],
        })
        return respond(JSON.stringify({ object: "response.compaction", output: [checkpoint] }))
      }),
    ),
  ).effect(`${model.provider} validates tools but ignores unrelated unsupported generation settings`, () =>
    Effect.gen(function* () {
      const request = ai.request({
        model,
        system: "Keep the context",
        messages: [
          Message.assistant({
            type: "tool-result",
            id: item.id,
            name: item.type,
            result: { type: "json", value: item },
            providerExecuted: true,
            providerMetadata: { [model.route.providerMetadataKey ?? model.provider]: { itemId: item.id } },
          }),
        ],
      })
      for (const [candidate, tag] of [
        [
          {
            ...request,
            tools: [
              ToolDefinition.make({
                name: "unsupported",
                description: "Generation only",
                inputSchema: {},
                native: { unsupported: {} },
              }),
            ],
          },
          "InvalidRequest",
        ],
        [
          { ...request, providerOptions: { contextManagement: "invalid-generation-option" } },
          model.provider === "xai" ? "UnsupportedOperation" : "InvalidRequest",
        ],
      ] as const) {
        const error = yield* AI.generate(candidate).pipe(Effect.flip)
        expect(error.reason._tag).toBe(tag)
        if (candidate.tools.length > 0) {
          const compactError = yield* ai.compact(candidate).pipe(Effect.flip)
          expect(compactError.reason._tag).toBe("InvalidRequest")
          continue
        }
        const response = yield* ai.compact(candidate)
        expect(response.replacement[0]?.content[0]?.type).toBe("compaction")
      }
    }),
  )
}

const retainedItems = [
  retained,
  {
    type: "message",
    id: "m"#;

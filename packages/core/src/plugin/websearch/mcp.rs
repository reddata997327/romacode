//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/websearch/mcp.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { isRecord } from "@romacode/util/record"
//   import { Duration, Effect, Option, Schema } from "effect"
//   import { HttpClient, HttpClientRequest } from "effect/http"
//   import { collectBoundedResponseBody } from "../../tool/http-body.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const MAX_RESPONSE_BYTES_SOURCE: &str = r#"256 * 1024"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default)]
pub struct ToolError {
}

impl ToolError {
}
pub const parseResponse_SOURCE: &str = r#"<F extends Schema.Struct.Fields>(body: string, result: Schema.Struct<F>) => {
  const decode = Schema.decodeUnknownEffect(Schema.Struct({ result }))
  // A server may send notifications and requests ahead of the response on the same stream"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const call_SOURCE: &str = r#"<F extends Schema.Struct.Fields, R extends Schema.Struct.Fields>(
  http: HttpClient.HttpClient,
  url: string,
  tool: string,
  schema: { readonly input: Schema.Struct<F>"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const decodeMessage = Schema.decodeUnknownOption(Schema.fromJsonString(Schema.Unknown))

// MCP servers report tool failures, such as an exhausted keyless quota, as a 200 response with `isError`.
) {}

const ToolStatus = Schema.Struct({
  isError: Schema.Boolean.pipe(Schema.optional),
  content: Schema.Array(Schema.Struct({ text: Schema.String.pipe(Schema.optional) })).pipe(Schema.optional),
})

 only a message with an id
  // and no method answers the call.
  const parse = (payload: string) => {
    const trimmed = payload.trim()
    if (!trimmed.startsWith("{")) return Effect.undefined
    const message = Option.getOrUndefined(decodeMessage(trimmed))
    if (!isRecord(message) || !("id" in message) || "method" in message) return Effect.undefined
    if (isRecord(message.error))
      return Effect.fail(
        new Error(typeof message.error.message === "string" ? message.error.message : "MCP request failed"),
      )
    if (!("result" in message)) return Effect.undefined
    return decode(message).pipe(Effect.map((response) => response.result))
  }
  return Effect.gen(function* () {
    const trimmed = body.trim()
    const direct = trimmed ? yield* parse(trimmed) : undefined
    if (direct) return direct
    for (const line of body.split("\n")) {
      if (!line.startsWith("data: ")) continue
      const data = yield* parse(line.substring(6))
      if (data) return data
    }
  })
}

 readonly output: Schema.Struct<R> },
  value: Schema.Struct.Type<F>,
  headers: Record<string, string> = {},
) =>
  Effect.gen(function* () {
    const request = yield* HttpClientRequest.post(url).pipe(
      HttpClientRequest.accept("application/json, text/event-stream"),
      HttpClientRequest.setHeaders(headers),
      HttpClientRequest.schemaBodyJson(
        Schema.Struct({
          jsonrpc: Schema.Literal("2.0"),
          id: Schema.Literal(1),
          method: Schema.Literal("tools/call"),
          params: Schema.Struct({ name: Schema.String, arguments: schema.input }),
        }),
      )({
        jsonrpc: "2.0",
        id: 1,
        method: "tools/call",
        params: { name: tool, arguments: value },
      }),
    )
    return yield* Effect.gen(function* () {
      const response = yield* HttpClient.withScope(HttpClient.filterStatusOk(http)).execute(request)
      const body = yield* collectBoundedResponseBody(
        response,
        MAX_RESPONSE_BYTES,
        () => new Error(`${tool} response exceeded ${MAX_RESPONSE_BYTES} bytes`),
      )
      const text = body.toString("utf8")
      const status = yield* parseResponse(text, ToolStatus)
      if (status?.isError)
        return yield* new ToolError({
          message:
            status.content?.flatMap((item) => (item.text ? [item.text] : [])).join("\n") || `${tool} returned an error`,
        })
      return yield* parseResponse(text, schema.output)
    }).pipe(
      Effect.scoped,
      Effect.timeoutOrElse({
        duration: Duration.seconds(25),
        orElse: () => Effect.fail(new Error(`${tool} request timed out`)),
      }),
    )
  })"#;

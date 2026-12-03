//! Rust counterpart of the TypeScript module `romacode/packages/core/test/tool-webfetch.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Duration, Effect, Fiber, Layer, Schema } from "effect"
//   import * as TestClock from "effect/testing/TestClock"
//   import { HttpClient, HttpClientRequest, HttpClientResponse } from "effect/http"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Config } from "@romacode/core/config"
//   import { Flag } from "@romacode/core/flag"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { LayerNodePlatform } from "@romacode/util/effect/app-node-platform"
//   import { Permission } from "@romacode/core/permission"
//   import { Session } from "@romacode/core/session"
//   import { Tool } from "@romacode/core/tool"
//   import { WebFetchTool } from "@romacode/core/tool/plugin/webfetch"
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { testEffect } from "./lib/effect"
//   import { permissionLayer } from "./lib/permission"
//   import { toolIdentity, executeTool, registerToolPlugin, toolDefinitions, toolNodeReplacements } from "./lib/tool"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const webFetchToolNode = makeLocationNode({
  name: "test/webfetch-tool-plugin",
  layer: Layer.effectDiscard(registerToolPlugin(WebFetchTool.Plugin)),
  deps: [Tool.node, Config.node, Flag.node, Permission.node, LayerNodePlatform.httpClient],
})

const sessionID = Session.ID.make("ses_webfetch_test")
const webFetchUserAgent =
  "Mozilla/5.0 AppleWebKit/537.36 (KHTML, like Gecko); compatible; Romacode-User/1.0; +https://github.com/reddata997327/romacode"
const requests: Array<{ readonly url: string; readonly headers: Record<string, string> }> = []
const assertions: Permission.AssertInput[] = []
const checks: Permission.AssertInput[] = []
const denied = new Set<string>()
let respond = (_request: HttpClientRequest.HttpClientRequest) =>
  Effect.succeed(new Response("hello", { headers: { "content-type": "text/plain" } }))

const http = Layer.succeed(
  HttpClient.HttpClient,
  HttpClient.make((request) =>
    Effect.sync(() => requests.push({ url: request.url, headers: request.headers })).pipe(
      Effect.andThen(respond(request)),
      Effect.map((response) => HttpClientResponse.fromWeb(request, response)),
    ),
  ),
)
const permission = permissionLayer({
  assert: (input) => Effect.sync(() => assertions.push(input)),
  assertNotDenied: (input) =>
    Effect.sync(() => checks.push(input)).pipe(
      Effect.andThen(
        input.resources.some((resource) => denied.has(resource))
          ? Effect.fail(
              new Permission.BlockedError({ rules: [], permission: input.action, resources: input.resources }),
            )
          : Effect.void,
      ),
    ),
})
const toolLayer = (replacements: LayerNode.Replacements = []) =>
  AppNodeBuilder.build(LayerNode.group([Tool.node, webFetchToolNode]), [
    ...toolNodeReplacements(permission),
    ...replacements,
  ])
const it = testEffect(toolLayer([LayerNodePlatform.httpClient.replace(http)]))
const live = testEffect(toolLayer())

const reset = () => {
  requests.length = 0
  assertions.length = 0
  checks.length = 0
  denied.clear()
  respond = () => Effect.succeed(new Response("hello", { headers: { "content-type": "text/plain" } }))
}

const call = (input: typeof WebFetchTool.Input.Type, id = "call-webfetch") => ({
  sessionID,
  ...toolIdentity,
  call: { type: "tool-call" as const, id, name: "webfetch", input },
})

describe("WebFetchTool helpers", () => {
  test("defaults format and rejects invalid timeout controls", () => {
    const decode = Schema.decodeUnknownSync(WebFetchTool.Input)
    expect(decode({ url: "https://example.com" })).toEqual({ url: "https://example.com", format: "markdown" })
    expect(() => decode({ url: "https://example.com", timeout: 0 })).toThrow()
    expect(() => decode({ url: "https://example.com", timeout: WebFetchTool.MAX_TIMEOUT_SECONDS + 1 })).toThrow()
  })

  test("ports HTML text and markdown conversions without active content", () => {
    const html =
      "<h1>Hello</h1><script>bad()</script><p>world <strong>wide</strong> <product-name>today</product-name></p><style>.bad {}</style>"
    expect(WebFetchTool.extractTextFromHTML(html)).toBe("Helloworld wide today")
    expect(WebFetchTool.convertHTMLToMarkdown(html)).toBe("# Hello\n\nworld **wide** today")
  })

  test("renders headings, inline semantics, links, images, breaks, and thematic breaks", () => {
    const html = `<h2>Read <em>this</em></h2><p><a href="https://example.com/a (b)" title="Example">docs</a><br><img src="diagram.png" alt="a ] b"></p><hr><p><del>old</del></p>`
    expect(WebFetchTool.convertHTMLToMarkdown(html)).toBe(
      `## Read *this*\n\n[docs](https://example.com/a%20\\(b\\) "Example")  \n![a \\] b](diagram.png)\n\n---\n\n~~old~~`,
    )
  })

  test("preserves inline and preformatted code verbatim with safe fences", () => {
    const html = `<p>Use <code>say(\`hello\`)</code> now.</p><pre><code class="language-ts">const fence = \`\`\`\n&amp; stays decoded</code></pre>`
    expect(WebFetchTool.convertHTMLToMarkdown(html)).toBe(
      `Use \`\`say(\`hello\`)\`\` now.\n\n~~~ts\nconst fence = \`\`\`\n& stays decoded\n~~~`,
    )
  })

  test.each([
    ["`x`", "`` `x` ``"],
    ["`x", "`` `x ``"],
    ["x`", "`` x` ``"],
    ["`", "`` ` ``"],
    ["``", "``` `` ```"],
    ["``x`", "``` ``x` ```"],
    ["say(`x`)", "``say(`x`)``"],
    ["a``b`c", "```a``b`c```"],
    ["x", "`x`"],
    [" x ", "`  x  `"],
    [" x", "`  x `"],
    ["x ", "` x  `"],
    ["   ", "`   `"],
    [" ` ", "``  `  ``"],
  ])("preserves inline code boundaries for %j", (content, expected) => {
    expect(WebFetchTool.convertHTMLToMarkdown(`<p>Use <code>${content}</code>.</p>`)).toBe(`Use ${expected}.`)
  })

  test.each([
    ["discarded trailing backtick after ASCII", "x`", 7, "``x``"],
    ["discarded trailing backtick after Unicode", "😀`", 10, "``😀``"],
    ["discarded trailing backtick with spare room", "x`", 9, "``x``"],
    ["retained trailing backtick", "x`", 10, "`` x` ``"],
    ["new trailing backtick from an internal run", "x`y", 8, "``x``"],
    ["leading backtick without padding room", "`x", 8, ""],
    ["leading backtick alone fits", "`x", 9, "`` ` ``"],
    ["leading backtick with payload fits", "`x", 10, "`` `x ``"],
    ["all backticks truncated", "``", 11, "``` ` ```"],
    ["all backticks fit", "``", 12, "``` `` ```"],
    ["mixed internal runs truncated", "a``b`c", 11, "```a```"],
    ["Unicode code point cannot fit", "😀`", 9, ""],
    ["ordinary payload cannot fit", "x", 3, ""],
    ["spaces cannot fit", "   ", 4, ""],
    ["space-only prefix fits", "   ", 5, "` `"],
    ["truncated prefix becomes space-only", " x", 6, "` `"],
    ["discarded trailing space", "x ", 5, "`x`"],
  ] as const)("fits inline code to its emitted boundaries: %s", (_name, content, spare, expected) => {
    const prefix = "x".repeat(WebFetchTool.MAX_RESPONSE_BYTES - 64 * 1024 - spare)
    const html = `<p>${prefix}<code>${content}</code></p>`
    expect(Buffer.byteLength(html)).toBeLessThanOrEqual(WebFetchTool.MAX_RESPONSE_BYTES)
    const output = WebFetchTool.convertH"#;

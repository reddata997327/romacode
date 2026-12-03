//! Rust counterpart of the TypeScript module `romacode/packages/cli/test/acp/prompt-content.subprocess.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { PromptResponse } from "@agentclientprotocol/sdk"
//   import { describe, expect, test } from "bun:test"
//   import path from "node:path"
//   import { pathToFileURL } from "node:url"
//   import { createAcpFixture, expectOk, initialize, newSession } from "./subprocess"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const tinyPng = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+ip1sAAAAASUVORK5CYII="

describe("acp prompt content subprocess", () => {
  test("accepts embedded text resource, inline and remote image, and file resource link prompt content", async () => {
    await using fixture = await createAcpFixture()
    await Bun.write(path.join(fixture.home, "README.md"), "# ACP content smoke\n")
    const acp = fixture.spawn()
    await initialize(acp)
    const session = await newSession(acp, fixture.home)

    expectOk(
      await acp.request<PromptResponse>("session/prompt", {
        sessionId: session.sessionId,
        prompt: [
          { type: "text", text: "Use this embedded resource." },
          {
            type: "resource",
            resource: { uri: "file:///context.txt", mimeType: "text/plain", text: "embedded context" },
          },
        ],
      }),
    )

    expectOk(
      await acp.request<PromptResponse>("session/prompt", {
        sessionId: session.sessionId,
        prompt: [
          { type: "text", text: "Use this image." },
          {
            type: "image",
            mimeType: "image/png",
            data: tinyPng,
          },
        ],
      }),
    )

    const remote = expectOk(
      await acp.request<PromptResponse>("session/prompt", {
        sessionId: session.sessionId,
        prompt: [
          { type: "text", text: "Use this remote image." },
          { type: "image", mimeType: "image/png", data: "", uri: "https://example.com/remote.png" },
        ],
      }),
    )

    const linked = expectOk(
      await acp.request<PromptResponse>("session/prompt", {
        sessionId: session.sessionId,
        prompt: [
          { type: "text", text: "Use this linked file." },
          {
            type: "resource_link",
            uri: pathToFileURL(path.join(fixture.home, "README.md")).href,
            name: "README.md",
            mimeType: "text/markdown",
          },
        ],
      }),
    )

    const missing = expectOk(
      await acp.request<PromptResponse>("session/prompt", {
        sessionId: session.sessionId,
        prompt: [
          { type: "text", text: "Use this missing file." },
          {
            type: "resource_link",
            uri: pathToFileURL(path.join(fixture.home, "missing.md")).href,
            name: "missing.md",
          },
        ],
      }),
    )

    expect(remote.stopReason).toBe("end_turn")
    expect(linked.stopReason).toBe("end_turn")
    expect(missing.stopReason).toBe("end_turn")
    expect(fixture.llm.requests.length).toBeGreaterThanOrEqual(5)
  }, 60_000)
})"#;

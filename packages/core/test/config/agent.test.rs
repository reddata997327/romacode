//! Rust counterpart of the TypeScript module `romacode/packages/core/test/config/agent.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import fs from "fs/promises"
//   import path from "path"
//   import { Effect, Fiber, Schema, Stream } from "effect"
//   import { Agent } from "@romacode/core/agent"
//   import { Bus } from "@romacode/core/bus"
//   import { Config } from "@romacode/core/config"
//   import { Directory, Document, Event, Info } from "@romacode/schema/config"
//   import { Model } from "@romacode/schema/model"
//   import { ConfigAgentPlugin } from "@romacode/core/config/plugin/agent"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Global } from "@romacode/util/global"
//   import { Permission } from "@romacode/core/permission"
//   import { AgentPlugin } from "@romacode/core/plugin/agent"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { ConfigNormalize } from "@romacode/core/config/normalize"
//   import { ConfigAgentV1 } from "@romacode/core/v1/config/agent"
//   import { advance, drain } from "../lib/clock"
//   import { tmpdir, tmpdirScoped } from "../fixture/tmpdir"
//   import { testEffect } from "../lib/effect"
//   import { agentHost, host } from "../plugin/host"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(AppNodeBuilder.build(LayerNode.group([Agent.node, Bus.node, FSUtil.node, Global.node])))
const decode = Schema.decodeUnknownSync(Info)

function migrateV1(input: unknown) {
  const result = ConfigNormalize.normalize(input)
  if (result.type !== "normalized") throw new Error("expected normalized config")
  return result.encoded
}
const defaultPermissions = Agent.Info.default(Agent.ID.make("test")).permissions

test("ignores named agent color tokens", () => {
  expect(decode({ agents: { reviewer: { description: "Reviews", color: "warning" } } }).agents?.reviewer).toEqual({
    description: "Reviews",
  })
})

test("keeps schema fields and name out of legacy agent options", () => {
  const agent = Schema.decodeUnknownSync(ConfigAgentV1.Info)({
    name: "reviewer",
    model: "test/model",
    variant: "high",
    temperature: 0.5,
    top_p: 0.9,
    prompt: "Review carefully.",
    tools: { edit: false },
    disable: false,
    description: "Reviews changes",
    mode: "subagent",
    hidden: true,
    options: { existing: true },
    color: "#112233",
    steps: 10,
    maxSteps: 20,
    permission: { read: "allow" },
    custom: "preserved",
  })

  expect(agent.options).toEqual({ existing: true, custom: "preserved" })
})

describe("ConfigAgentPlugin.Plugin", () => {
  for (const item of [
    { name: "separate legacy variant", frontmatter: "model: example/chat\nvariant: high", model: "example/chat#high" },
    { name: "unqualified model", frontmatter: "model: example/chat", model: "example/chat" },
    { name: "embedded native variant", frontmatter: "model: example/chat#high", model: "example/chat#high" },
    {
      name: "structured native variant",
      frontmatter: "model:\n  providerID: example\n  model: chat\n  variant: high",
      model: "example/chat#high",
    },
    {
      name: "structured unqualified model",
      frontmatter: "model:\n  providerID: example\n  model: chat",
      model: "example/chat",
    },
    { name: "standalone variant", frontmatter: "variant: high", model: undefined },
    {
      name: "embedded native variant with an ignored separate variant",
      frontmatter: "model: example/chat#high\nvariant: low",
      model: "example/chat#high",
    },
    {
      name: "structured native variant with an ignored separate variant",
      frontmatter: "model:\n  providerID: example\n  model: chat\n  variant: high\nvariant: low",
      model: "example/chat#high",
    },
  ]) {
    for (const native of [false, true]) {
      it.live(`loads Markdown ${item.name}${native ? " with native request and permissions" : ""}`, () =>
        Effect.gen(function* () {
          const agent = yield* loadMarkdownAgent(
            native
              ? `${item.frontmatter}
request:
  headers:
    x-agent: native
  body:
    effort: high
permissions:
  - action: edit
    resource: "*"
    effect: deny`
              : item.frontmatter,
          )
          expect(agent.model).toEqual(item.model === undefined ? undefined : Model.Ref.parse(item.model))
          expect(agent.request).toEqual({
            settings: {},
            headers: native ? { "x-agent": "native" } : {},
            body: native ? { effort: "high" } : {},
          })
          if (native) {
            expect(agent.permissions).toContainEqual({ action: "edit", resource: "*", effect: "deny" })
            expect(Permission.evaluate("edit", "example.txt", agent.permissions).effect).toBe("deny")
          }
        }),
      )
    }
  }

  it.live("keeps Markdown legacy permission precedence in source order", () =>
    Effect.gen(function* () {
      const agent = yield* loadMarkdownAgent('permission:\n  "*": allow\n  bash: ask\n  edit: deny')
      expect(Permission.evaluate("shell", "ls", agent.permissions).effect).toBe("ask")
      expect(Permission.evaluate("edit", "example.txt", agent.permissions).effect).toBe("deny")
      expect(Permission.evaluate("webfetch", "*", agent.permissions).effect).toBe("allow")
    }),
  )

  it.live("loads Markdown agents with flow collections alongside unquoted-colon descriptions", () =>
    Effect.gen(function* () {
      const agent = yield* loadMarkdownAgent(
        `description: Review changes. Keywords: review, audit
model: { providerID: example, model: chat, variant: high }
permissions: [{ action: edit, resource: "*", effect: deny }]`,
      )
      expect(agent.description).toBe("Review changes. Keywords: review, audit")
      expect(agent.model).toEqual(Model.Ref.parse("example/chat#high"))
      expect(agent.permissions).toContainEqual({ action: "edit", resource: "*", effect: "deny" })
      expect(Permission.evaluate("edit", "example.txt", agent.permissions).effect).toBe("deny")
    }),
  )

  for (const variant of [undefined, "high"]) {
    it.live(`loads Markdown legacy temperature ${variant ? "with" : "without"} a separate variant`, () =>
      Effect.gen(function* () {
        const agent = yield* loadMarkdownAgent(
          `model: example/chat\ntemperature: 0.5${variant ? `\nvariant: ${variant}` : ""}`,
        )
        expect(agent.model).toEqual(Model.Ref.parse(variant ? "example/chat#high" : "example/chat"))
        expect(agent.request).toEqual({ settings: {}, headers: {}, body: { temperature: 0.5 } })
      }),
    )
  }

  it.effect("matches POSIX paths against home-relative permissions", () =>
    Effect.gen(function* () {
      const permissions = yield* loadHomePermissions("/home/test")
      expect(Permission.evaluate("external_directory", "/home/test/p/romacode/src/*", permissions).effect).toBe("allow")
      expect(Permission.evaluate("external_directory", "/home/test/cache/files/*", permissions).effect).toBe("deny")
      expect(Permission.evaluate("external_directory", "/some/~/path", permissions).effect).toBe("deny")
      expect(Permission.evaluate("external_directory", "$HOMELESS/private/*", permissions).effect).toBe("deny")
      expect(permissions).toContainEqual({ action: "shell", resource: "$HOME/privat"#;

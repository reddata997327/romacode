//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/optimize.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { SystemPart } from "@romacode/ai/effect"
//   import { Agent } from "@romacode/core/agent"
//   import { Plugin } from "@romacode/core/plugin"
//   import { PluginHooks } from "@romacode/core/plugin/hooks"
//   import { PluginHost } from "@romacode/core/plugin/host"
//   import { IdentityPlugin } from "@romacode/core/plugin/identity"
//   import { OptimizePlugin } from "@romacode/core/plugin/optimize"
//   import { Session } from "@romacode/core/session"
//   import { SessionSystemPrompt } from "@romacode/core/session/system-prompt"
//   import type { SessionHooks } from "@romacode/plugin/effect/session"
//   import { Model } from "@romacode/schema/model"
//   import { Provider } from "@romacode/core/provider"
//   import { Effect } from "effect"
//   import { testEffect } from "../lib/effect"
//   import { PluginTestLayer } from "./fixture"
//   import PROMPT_META from "../../src/plugin/system-prompt/meta.txt"
//   import PROMPT_GPT from "../../src/plugin/system-prompt/gpt.txt"
//   import PROMPT_GPT_6_2 from "../../src/plugin/system-prompt/gpt-6.2.txt"
//   import PROMPT_ASTRA from "../../src/plugin/system-prompt/gpt-astra.txt"
//   import PROMPT_TRINITY from "../../src/plugin/system-prompt/trinity.txt"
//   import PROMPT_ANTHROPIC from "../../src/plugin/system-prompt/anthropic.txt"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(PluginTestLayer)
const fallback = SessionSystemPrompt.make([])
const appended = `${fallback}\n\n${SessionSystemPrompt.render(PROMPT_ANTHROPIC, [])}`
const makeHost = Effect.gen(function* () {
  const agents = yield* Agent.Service
  const plugins = yield* Plugin.Service
  yield* agents.transform((editor) => editor.update(Agent.ID.make("build"), () => {}))
  return yield* PluginHost.make(plugins, "test")
})

const context = (id: string, system = fallback): SessionHooks["context"] => ({
  sessionID: Session.ID.make("ses_model_optimization"),
  agent: Agent.ID.make("build"),
  model: Model.Ref.make({ providerID: Provider.ID.make("test"), id: Model.ID.make(id) }),
  system: [SystemPart.make(system)],
  messages: [],
  tools: Object.fromEntries(
    ["shell", "read", "grep", "glob", "edit", "write", "patch"].map((name) => [
      name,
      { description: name, input: { type: "object" } },
    ]),
  ),
  options: {},
})

describe("OptimizePlugin", () => {
  it.effect("selects model-lab prompts through session context hooks", () =>
    Effect.gen(function* () {
      const catalog = yield* Provider.Service
      const hooks = yield* PluginHooks.Service
      const pluginHost = yield* makeHost
      yield* catalog.transform((editor) => {
        for (const id of [
          "gpt-5",
          "gpt-4.1",
          "gpt-5-codex",
          "gpt-6",
          "gpt-6-astra",
          "gpt-5-astra",
          "gpt-35-turbo",
          "chatgpt-4o-latest",
          "gpt-6.1-sol",
          "gpt-6-1-sol",
          "openai-gpt-61-sol",
          "gpt-oss-120b",
          "gpt-6.2-sol",
          "gpt-6-2-sol",
          "openai-gpt-62-sol",
          "gpt-6.2-astra",
          "gpt-sol-latest",
          "gpt-latest",
          "gpt-6.3-sol",
          "gpt-7",
        ])
          editor.models.update(Provider.ID.make("test"), Model.ID.make(id), () => {})
        editor.models.update(Provider.ID.make("test"), Model.ID.make("meta/muse-spark-1.1"), (model) => {
          model.name = "Muse Spark"
        })
      })
      yield* Effect.forEach(OptimizePlugin.Plugins, (plugin) => plugin.effect(pluginHost), {
        discard: true,
      })
      const cases = [
        ["gpt-5", PROMPT_GPT],
        ["gpt-4.1", PROMPT_GPT],
        ["o3", fallback],
        ["gpt-5-codex", PROMPT_GPT],
        ["gpt-6", PROMPT_GPT],
        ["gpt-6-astra", PROMPT_ASTRA],
        ["gpt-5-astra", PROMPT_ASTRA],
        ["gpt-35-turbo", PROMPT_GPT],
        ["chatgpt-4o-latest", PROMPT_GPT],
        ["gpt-6.1-sol", PROMPT_GPT],
        ["gpt-6-1-sol", PROMPT_GPT],
        ["openai-gpt-61-sol", PROMPT_GPT],
        ["gpt-oss-120b", PROMPT_GPT],
        ["gpt-6.2-sol", PROMPT_GPT_6_2],
        ["gpt-6-2-sol", PROMPT_GPT_6_2],
        ["openai-gpt-62-sol", PROMPT_GPT_6_2],
        ["gpt-6.2-astra", PROMPT_GPT_6_2],
        ["gpt-sol-latest", PROMPT_GPT_6_2],
        ["gpt-latest", PROMPT_GPT_6_2],
        ["gpt-6.3-sol", PROMPT_GPT],
        ["gpt-7", PROMPT_GPT],
        ["gemini-2.5-pro", fallback],
        ["claude-sonnet-4", appended],
        ["kimi-k2", fallback],
        ["trinity", PROMPT_TRINITY],
        ["meta/muse-spark-1.1", `${fallback}\n\n${SessionSystemPrompt.render(PROMPT_META, [])}`],
        ["llama-3.3", fallback],
      ] as const

      yield* Effect.forEach(
        cases,
        ([id, expected]) => {
          const event = context(id)
          return hooks
            .trigger("session", "context", event)
            .pipe(
              Effect.tap(() =>
                Effect.sync(() =>
                  expect(event.system.map((part) => part.text)).toEqual([
                    SessionSystemPrompt.render(expected, Object.keys(event.tools)),
                  ]),
                ),
              ),
            )
        },
        { discard: true },
      )
    }),
  )

  it.effect("renders the OpenAI prompt without changing tools or project instructions", () =>
    Effect.gen(function* () {
      const catalog = yield* Provider.Service
      const hooks = yield* PluginHooks.Service
      const pluginHost = yield* makeHost
      yield* catalog.transform((editor) =>
        editor.models.update(Provider.ID.make("test"), Model.ID.make("gpt-5"), () => {}),
      )
      yield* OptimizePlugin.OpenAIPlugin.effect(pluginHost)
      const event = context("gpt-5")
      event.system.push(SystemPart.make("Project instructions"))
      event.tools.shell = { description: "Run a command", input: { type: "object" } }

      yield* hooks.trigger("session", "context", event)

      expect(event.system.map((part) => part.text)).toEqual([
        SessionSystemPrompt.render(PROMPT_GPT, Object.keys(event.tools)),
        "Project instructions",
      ])
      expect(event.system[0]?.text).not.toContain("${ROMACODE_TOOL_GUIDANCE}")
      expect(Object.keys(event.tools).sort()).toEqual(["edit", "glob", "grep", "patch", "read", "shell", "write"])
    }),
  )

  it.effect("appends the Anthropic prompt to the baseline without changing tools or project instructions", () =>
    Effect.gen(function* () {
      const catalog = yield* Provider.Service
      const hooks = yield* PluginHooks.Service
      const pluginHost = yield* makeHost
      yield* catalog.transform((editor) =>
        editor.models.update(Provider.ID.make("test"), Model.ID.make("claude-sonnet-4"), () => {}),
      )
      yield* OptimizePlugin.AnthropicPlugin.effect(pluginHost)
      const event = context("claude-sonnet-4")
      event.system.push(SystemPart.make("Project instructions"))

      yield* hooks.trigger("session", "context", event)

      const baseline = SessionSystemPrompt.render(fallback, Object.keys(event.tools))
      expect(event.system.map((part) => part.text)).toEqual([
        `${baseline}\n\n${SessionSystemPrompt.render(PROMPT_ANTHROPIC, Object.keys(event.tools))}`,
        "Project instructions",
      ])
      expect(event.system[0]?.text.startsWith(baseline)).toBe(true)
      expect(Object.keys(event.tools).s"#;

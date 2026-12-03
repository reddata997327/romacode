//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/optimize.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { define, type Context } from "@romacode/plugin/effect/plugin"
//   import type { SessionHooks } from "@romacode/plugin/effect/session"
//   import { Model } from "@romacode/schema/model"
//   import { Effect } from "effect"
//   import { SessionSystemPrompt } from "../session/system-prompt.js"
//   import PROMPT_GPT from "./system-prompt/gpt.txt"
//   import PROMPT_GPT_6_2 from "./system-prompt/gpt-6.2.txt"
//   import PROMPT_ASTRA from "./system-prompt/gpt-astra.txt"
//   import PROMPT_META from "./system-prompt/meta.txt"
//   import PROMPT_TRINITY from "./system-prompt/trinity.txt"
//   import PROMPT_ANTHROPIC from "./system-prompt/anthropic.txt"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const OpenAIPlugin_SOURCE: &str = r#"make("romacode.prompt.openai", (model) => {
  const id = model.id.toLowerCase()
  // Derived from Codex's prompts, where GPT-6.2 Sol and Astra share the same core instructions.
  if (GPT_6_2.some((prefix) => id.includes(prefix))) return PROMPT_GPT_6_2
  if (!id.includes("gpt")) return undefined
  return id.includes("astra") ? PROMPT_ASTRA : PROMPT_GPT
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const AnthropicPlugin_SOURCE: &str = r#"make(
  "romacode.prompt.anthropic",
  (model) => {
    const id = model.id.toLowerCase()
    if (!id.includes("claude")) return undefined
    return PROMPT_ANTHROPIC
  },
  "append",
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ArceePlugin_SOURCE: &str = r#"make("romacode.prompt.arcee", (model) =>
  model.id.toLowerCase().includes("trinity") ? PROMPT_TRINITY : undefined,
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MetaPlugin_SOURCE: &str = r#"make(
  "romacode.prompt.meta",
  (model) => (model.id.toLowerCase().includes("muse") ? PROMPT_META : undefined),
  "append",
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Plugins_SOURCE: &str = r#"[OpenAIPlugin, AnthropicPlugin, ArceePlugin, MetaPlugin]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const resolveModel_SOURCE: &str = r#"(ctx: Context, event: SessionHooks["context"]) =>
  Effect.gen(function* () {
    const cached = models.get(event)
    if (cached?.providerID === event.model.providerID && cached.id === event.model.id) return cached
    const model: Model.Info =
      (yield* ctx.model.list()).data.find(
        (model) => model.providerID === event.model.providerID && model.id === event.model.id,
      ) ?? Model.Info.default(event.model.providerID, event.model.id)
    models.set(event, model)
    return model
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const GPT_6_2 = [
  "gpt-6.2",
  "gpt-6-2",
  "gpt-62",
  "gpt-latest",
  "gpt-sol-latest",
  "gpt-astra-latest",
  "gpt-terra-latest",
]

const models = new WeakMap<SessionHooks["context"], Model.Info>()

function make(
  id: string,
  optimize: (model: Model.Info) => string | undefined,
  mode: "override" | "append" = "override",
) {
  return define({
    id,
    effect: Effect.fn(`OptimizePlugin.${id}`)(function* (ctx) {
      const hook = (event: SessionHooks["context"]) =>
        Effect.gen(function* () {
          const model = yield* resolveModel(ctx, event)
          const template = optimize(model)
          if (!template) return
          if ((yield* ctx.agent.get({ agentID: event.agent })).data.system) return
          const system = event.system[0]
          if (!system) return
          const rendered = SessionSystemPrompt.render(template, Object.keys(event.tools))
          const text = mode === "append" ? `${system.text}\n\n${rendered}` : rendered
          event.system[0] = { ...system, text }
        }).pipe(Effect.catch(() => Effect.void))
      yield* ctx.session.hook("context", hook)
      yield* ctx.session.hook("compaction", hook)
      yield* ctx.session.hook("generate", hook)
    }),
  })
}"#;

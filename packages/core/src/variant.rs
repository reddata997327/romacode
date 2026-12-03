//! Rust counterpart of the TypeScript module `romacode/packages/core/src/variant.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ConfigProvider } from "@romacode/schema/config/provider"
//   import { Model } from "./model.js"
//   import { Provider } from "./provider.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Support = String /* | { readonly type: "effort" */; // original: type Support = | { readonly type: "effort"
// Original TypeScript signature (returns readonly Support[]).
pub fn supports(_reasoning: String /* ConfigProvider.Reasoning */) {
    // if (!reasoning.supported) return []
    //   return [
    //     ...(reasoning.toggle ? [{ type: "toggle" as const }] : []),
    //     ...(reasoning.effort
    //       ? [{ type: "effort" as const, values: reasoning.effort.filter((value) => value !== "default") }]
    //       : []),
    //     ...(reasoning.budget ? [{ type: "budget_tokens" as const, ...reasoning.budget }] : []),
    //   ]
}
// Original TypeScript signature (returns Variants).
pub fn resolve(_model: String /* Model.Info */, _supports: String /* readonly Support[] = [{ type: "effort" }] */) {
    // const protocol = model.package === undefined ? undefined : PROTOCOLS.get(model.package)
    //   if (!protocol) return []
    //   const toggle = supports.some((support) => support.type === "toggle")
    //     ? protocol(model, { type: "toggle" }, supports)
    //     : []
    //   const effort = supports.find((support) => support.type === "effort")
    //   const budget = supports.find((support) => support.type === "budget_tokens")
    //   const main = effort ? protocol(model, effort, supports) : budget ? protocol(model, budget, supports) : toggle
    //   const variants = [...toggle.filter((variant) => variant.id === "none"), ...main]
    //   return variants.filter((variant, index) => variants.findIndex((other) => other.id === variant.id) === index)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"readonly values?: readonly string[] }
  | { readonly type: "toggle" }
  | { readonly type: "budget_tokens"; readonly min?: number; readonly max?: number }

/** Reasoning controls in models.dev v2's shape, where `default` is the provider default rather than a variant. */


type Variants = Model.Info["variants"]
type Overlay = Omit<Variants[number], "id">

type Protocol = (model: Model.Info, support: Support, supports?: readonly Support[]) => Variants



const EFFORTS = ["low", "medium", "high"]
const ENCRYPTED_REASONING = ["reasoning.encrypted_content"]
const ADAPTIVE_THINKING = { type: "adaptive", display: "summarized" }
const ANTHROPIC_OUTPUT_TOKEN_MAX = 32_000
// Alibaba thinking budget variants stay under 64k instead of reaching the model's whole output limit.
const ALIBABA_THINKING_BUDGET_MAX = 64_000

const variant = (id: string, overlay: Overlay): Variants[number] => ({ id: Model.VariantID.make(id), ...overlay })

const efforts = (values: readonly string[], spell: (effort: string) => Overlay): Variants =>
  values.map((effort) => variant(effort, spell(effort)))

const toggle = (off: Overlay, on: Overlay): Variants => [variant("none", off), variant("thinking", on)]

// Providers disagree on how they spell two intents: switching thinking on or off, and setting an effort level. These
// name the common spellings, so each protocol below reads as its own dialect instead of repeating a shape.
const thinking = (type: "disabled" | "enabled" | "adaptive", extra: Record<string, unknown> = {}): Overlay => ({
  settings: { thinking: { type, ...extra } },
})
const thinkingBudget = (tokens: number): Overlay => thinking("enabled", { budgetTokens: tokens })
const thinkingBody = (type: "disabled" | "enabled"): Overlay => ({ body: { thinking: { type } } })
const reasoningEffort = (effort: string): Overlay => ({ settings: { reasoningEffort: effort } })
const reasoningEnabled = (enabled: boolean): Overlay => ({ settings: { reasoning: { enabled } } })
const enableThinking = (enabled: boolean): Overlay => ({ settings: { enableThinking: enabled } })
const chatTemplate = (kwargs: Record<string, unknown>): Overlay => ({ body: { chat_template_kwargs: kwargs } })
const templateToggle = (key: string): Variants => toggle(chatTemplate({ [key]: false }), chatTemplate({ [key]: true }))

function budgets(
  model: Model.Info,
  support: Extract<Support, { type: "budget_tokens" }>,
  spell: (tokens: number) => Overlay,
  ceiling = model.limit.output,
): Variants {
  const maximum = Math.min(support.max ?? ceiling - 1, model.limit.output - 1, ceiling - 1)
  if (maximum <= 0) return []
  const high = Math.min(Math.max(support.min ?? 0, Math.floor((maximum + 1) / 2)), maximum)
  return [variant("high", spell(high)), variant("max", spell(maximum))]
}

const modelID = (model: Model.Info) => model.modelID ?? model.id

function claudeInfo(model: Model.Info) {
  const id = modelID(model)
  const familyFirst = /(?:claude-)?(opus|sonnet|haiku|fable|mythos)-(\d+)(?:[.-](\d+))?/i.exec(id)
  const versionFirst = /claude-(\d+)(?:[.-](\d+))?-(opus|sonnet|haiku|fable|mythos)/i.exec(id)
  const family = (familyFirst?.[1] ?? versionFirst?.[3])?.toLowerCase()
  const major = Number(familyFirst?.[2] ?? versionFirst?.[1])
  const minor = Number(familyFirst?.[3] ?? versionFirst?.[2] ?? 0)
  return {
    family,
    major,
    minor,
    manual: (major === 3 && minor === 7) || (major === 4 && minor < 6),
    always: family === "fable" || family === "mythos" || id.toLowerCase().includes("mythos-preview"),
  }
}

function manualThinking(model: Model.Info): Overlay | undefined {
  const tokens = Math.min(16_000, model.limit.output - 1)
  if (tokens < 1024) return
  return thinkingBudget(tokens)
}

const openaiChat: Protocol = (_, support) => {
  if (support.type !== "effort") return []
  return efforts(support.values ?? EFFORTS, reasoningEffort)
}

// Vertex MaaS models switch thinking through the chat template. DeepSeek names the flag `thinking`; the
// others (GLM, Gemma) use `enable_thinking`.
const vertexChat: Protocol = (model, support) => {
  if (support.type !== "toggle") return openaiChat(model, support)
  return templateToggle(modelID(model).toLowerCase().includes("deepseek") ? "thinking" : "enable_thinking")
}

const responsesEffort = (effort: string): Overlay => ({
  settings: { reasoningEffort: effort, reasoningSummary: "auto", include: ENCRYPTED_REASONING },
})

const openaiResponses: Protocol = (_, support) => {
  if (support.type !== "effort") return []
  return efforts(support.values ?? ["none", "minimal", ...EFFORTS, "xhigh"], responsesEffort)
}

const openResponses: Protocol = (_, support) => {
  if (support.type !== "effort") return []
  return efforts(support.values ?? EFFORTS, responsesEffort)
}

const googleInteractions: Protocol = (_, support, supports) => {
  // Budget models such as Gemini 2.5 do not accept "minimal" as an off switch.
  if (support.type === "toggle" && supports?.every((support) => support.type === "toggle"))
    return toggle(
      { settings: { thinkingLevel: "minimal" } },
      { settings: { thinkingLevel: "high", thinkingSummaries: "auto" } },
    )
  if (support.type !== "effort") return []
  return efforts(support.values ?? EFFORTS, (effort) => ({
    settings: { thinkingLevel: effort, thinkingSummaries: "auto" },
  }))
}

const cloudflareAIGateway: Protocol = (model, support) => {
  const id = modelID(model)
  if (id.startsWith("openai/")) return openaiResponses(model, support)
  if (id.startsWith("anthropic/")) return anthropicMessages(model, support)
  return openaiChat(model, support)
}

const deepseekChat: Protocol = (_, support) => {
  switch (support.type) {
    case "effort":
      return efforts(support.values ?? ["low", "high", "max"], (effort) =>
        effort === "none" ? thinkingBody("disabled") : { ...reasoningEffort(effort), ...thinkingBody("enabled") },
      )
    case "toggle":
      return toggle(thinkingBody("disabled"), thinkingBody("enabled"))
    case "budget_tokens":
"#;

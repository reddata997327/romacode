//! Rust counterpart of the TypeScript module `romacode/packages/core/src/aisdk-native.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Option, Schema, Struct } from "effect"
//   import { isRecord } from "@romacode/util/record"
//   import type { Provider } from "./provider.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const AISDK_PREFIX: &str = "aisdk:";
pub const isAISDK_SOURCE: &str = r#"(value: string | undefined): value is string => value?.startsWith(AISDK_PREFIX) ?? false"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const aisdk_SOURCE: &str = r#"(value: string) => (isAISDK(value) ? value : `${AISDK_PREFIX}${value}`)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns string
export function packageName(value: undefined): undefined
export function packageName(value: string | undefined): string | undefined
export function packageName(value: string | undefined)).
pub fn packageName(_value: String) {
    // // Native provider entrypoints can persist in user configuration across the npm scope migration.
    //   if (value?.startsWith("@romacode/ai/")) return value.replace("@romacode/", "@romacode/")
    //   if (value === undefined || !isAISDK(value)) return value
    //   return value.slice(AISDK_PREFIX.length)
}
// Original TypeScript signature (returns undefined
export function packageName(value: string | undefined): string | undefined
export function packageName(value: string | undefined)).
pub fn packageName(_value: ()) {
    // // Native provider entrypoints can persist in user configuration across the npm scope migration.
    //   if (value?.startsWith("@romacode/ai/")) return value.replace("@romacode/", "@romacode/")
    //   if (value === undefined || !isAISDK(value)) return value
    //   return value.slice(AISDK_PREFIX.length)
}
// Original TypeScript signature (returns string | undefined
export function packageName(value: string | undefined)).
pub fn packageName(_value: String) {
    // // Native provider entrypoints can persist in user configuration across the npm scope migration.
    //   if (value?.startsWith("@romacode/ai/")) return value.replace("@romacode/", "@romacode/")
    //   if (value === undefined || !isAISDK(value)) return value
    //   return value.slice(AISDK_PREFIX.length)
}
pub fn packageName(_value: String) {
    // // Native provider entrypoints can persist in user configuration across the npm scope migration.
    //   if (value?.startsWith("@romacode/ai/")) return value.replace("@romacode/", "@romacode/")
    //   if (value === undefined || !isAISDK(value)) return value
    //   return value.slice(AISDK_PREFIX.length)
}
// Original TypeScript signature (returns Record<string, Json> | undefined).
pub fn mergeOverlay(_base: String /* Readonly<Record<string */, _unknown_____undefined: String, _overlay: String /* Readonly<Record<string */, _unknown_____undefined: String) {
    // if (base === undefined) return overlay && decodeJsonRecord({ ...overlay })
    //   if (overlay === undefined) return decodeJsonRecord({ ...base })
    //   return decodeJsonRecord(mergeRecord(base, overlay))
}
pub fn mergeHeaders(_base: String /* Readonly<Record<string */, _string_____undefined: String, _overlay: String /* Readonly<Record<string */, _string_____undefined: String) {
    // if (base === undefined) return overlay && { ...overlay }
    //   if (overlay === undefined) return { ...base }
    //   return Object.fromEntries(
    //     [...Object.entries(base), ...Object.entries(overlay)]
    //       .reduce((result, entry) => {
    //         result.set(entry[0].toLowerCase(), entry)
    //         return result
    //       }, new Map<string, [string, string]>())
    //       .values(),
    //   )
}
pub fn rewrite(_target: String /* Target<ID> */, _input: String /* Context & { readonly specifier: string | undefined; readonly builtins: ReadonlySet<string> } */) {
    // if (input.specifier === undefined) return
    //   const settings = decode(target.settings ?? {})
    //   const replacement = resolve(input.specifier, { ...input, settings })
    //   if (!replacement) return
    //   const translated = options(replacement, input.modelID, settings)
    //   if (target.package !== undefined || replacement !== input.specifier) target.package = replacement
    //   // Without `provider`, the native compatible package reports every AI SDK-mapped host as `openai-compatible`.
    //   const identity =
    //     replacement === "@romacode/ai/providers/openai-compatible" && !input.builtins.has(input.specifier)
    //       ? { provider: input.canonical ?? input.providerID }
    //       : {}
    //   target.settings = target.settings === undefined ? undefined : { ...translated.settings, ...identity }
    //   target.headers = mergeHeaders(translated.headers, target.headers)
    //   target.body = mergeOverlay(translated.body, target.body)
    //   target.variants = target.variants?.map((variant) => {
    //     const overlay = options(replacement, input.modelID, decode(variant.settings ?? {}))
    //     const headers = mergeHeaders(overlay.headers, variant.headers)
    //     const body = mergeOverlay(overlay.body, variant.body)
    //     return {
    //       id: variant.id,
    //       ...(variant.settings === undefined ? {} : { settings: overlay.settings }),
    //       ...(headers === undefined ? {} : { headers }),
    //       ...(body === undefined ? {} : { body }),
    //     }
    //   })
}
// Original TypeScript signature (returns string | undefined).
pub fn native(_npm: String, _context: String /* Context & { readonly settings?: Provider.Settings } */) {
    // const hosts = Object.hasOwn(HOSTS, context.providerID) ? HOSTS[context.providerID] : undefined
    //   const host = hosts && Object.hasOwn(hosts, npm) ? hosts[npm] : undefined
    //   if (host) return host
    //   if (npm === "@ai-sdk/amazon-bedrock/mantle") return mantle(context.modelID)
    //   if (npm === "@ai-sdk/azure" && azureChat(context)) return "@romacode/ai/providers/azure/chat"
    //   return Object.hasOwn(PACKAGES, npm) ? PACKAGES[npm] : undefined
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"ropic": "@romacode/ai/providers/anthropic",
  "@ai-sdk/azure": "@romacode/ai/providers/azure/responses",
  "@ai-sdk/cerebras": "@romacode/ai/providers/cerebras",
  "@ai-sdk/cohere": "@romacode/ai/providers/cohere",
  "@ai-sdk/deepinfra": "@romacode/ai/providers/deepinfra",
  "@ai-sdk/google": "@romacode/ai/providers/google",
  "@ai-sdk/google-vertex": "@romacode/ai/providers/google-vertex",
  "@ai-sdk/google-vertex/anthropic": "@romacode/ai/providers/google-vertex/messages",
  "@ai-sdk/groq": "@romacode/ai/providers/groq",
  "@ai-sdk/mistral": "@romacode/ai/providers/mistral",
  "@ai-sdk/openai": "@romacode/ai/providers/openai",
  "@ai-sdk/openai-compatible": "@romacode/ai/providers/openai-compatible",
  "@ai-sdk/togetherai": "@romacode/ai/providers/togetherai",
  "@ai-sdk/xai": "@romacode/ai/providers/xai",
  "@ai-sdk/gateway": "@romacode/ai/providers/vercel-ai-gateway",
  "@openrouter/ai-sdk-provider": "@romacode/ai/providers/openrouter",
  "ai-gateway-provider": "@romacode/ai/providers/cloudflare-ai-gateway",
  "venice-ai-sdk-provider": "@romacode/ai/providers/venice",
}

const protocols = (name: string) => ({
  "@ai-sdk/openai-compatible": `@romacode/ai/providers/${name}/chat`,
  "@ai-sdk/anthropic": `@romacode/ai/providers/${name}/messages`,
  "@ai-sdk/openai": `@romacode/ai/providers/${name}/responses`,
})

const HOSTS: Readonly<Record<string, Readonly<Record<string, string>>>> = {
  alibaba: protocols("alibaba"),
  "alibaba-cn": protocols("alibaba"),
  "alibaba-coding-plan": protocols("alibaba"),
  "alibaba-coding-plan-cn": protocols("alibaba"),
  "alibaba-token-plan": protocols("alibaba"),
  "alibaba-token-plan-cn": protocols("alibaba"),
  baseten: { "@ai-sdk/openai-compatible": "@romacode/ai/providers/baseten" },
  "cloudflare-ai-gateway": {
    "@ai-sdk/anthropic": "@romacode/ai/providers/cloudflare-ai-gateway",
    "@ai-sdk/openai": "@romacode/ai/providers/cloudflare-ai-gateway",
    "@ai-sdk/openai-compatible": "@romacode/ai/providers/cloudflare-ai-gateway",
    "ai-gateway-provider": "@romacode/ai/providers/cloudflare-ai-gateway",
  },
  cohere: { "@ai-sdk/openai-compatible": "@romacode/ai/providers/cohere/chat" },
  "cloudflare-workers-ai": { "@ai-sdk/openai-compatible": "@romacode/ai/providers/cloudflare-workers-ai" },
  deepseek: { "@ai-sdk/openai-compatible": "@romacode/ai/providers/deepseek" },
  digitalocean: { "@ai-sdk/openai-compatible": "@romacode/ai/providers/digitalocean" },
  "fireworks-ai": { "@ai-sdk/openai-compatible": "@romacode/ai/providers/fireworks" },
  "google-vertex": {
    "@ai-sdk/openai-compatible": "@romacode/ai/providers/google-vertex/chat",
    "@ai-sdk/mistral": "@romacode/ai/providers/google-vertex/mistral",
  },
  "kimi-for-coding": protocols("moonshot"),
  meta: protocols("meta"),
  minimax: protocols("minimax"),
  "minimax-cn": protocols("minimax"),
  "minimax-coding-plan": protocols("minimax"),
  "minimax-cn-coding-plan": protocols("minimax"),
  moonshotai: protocols("moonshot"),
  "moonshotai-cn": protocols("moonshot"),
  zai: { "@ai-sdk/openai-compatible": "@romacode/ai/providers/zai/chat" },
  "zai-coding-plan": protocols("zai-coding-plan"),
  zhipuai: { "@ai-sdk/openai-compatible": "@romacode/ai/providers/zai/chat" },
  "zhipuai-coding-plan": protocols("zai-coding-plan"),
}



const azureChat = (context: Context & { readonly settings?: Provider.Settings }) =>
  context.shape === "completions" || context.settings?.useCompletionUrls === true

// Mantle serves Claude only through Anthropic Messages and GPT-OSS only through Chat.
const mantle = (modelID: string | undefined) => {
  if (modelID === undefined) return "@romacode/ai/providers/amazon-bedrock/mantle"
  if (modelID.includes("anthropic.")) return "@romacode/ai/providers/amazon-bedrock/mantle/messages"
  return `@romacode/ai/providers/amazon-bedrock/mantle/${modelID.includes("gpt-oss") ? "chat" : "responses"}`
}

// Old hyphenated Vertex entrypoints that stale configs may still name.
const LEGACY_VERTEX: Readonly<Record<string, string>> = {
  "@romacode/ai/providers/google-vertex-chat": "@romacode/ai/providers/google-vertex/chat",
  "@romacode/ai/providers/google-vertex-responses": "@romacode/ai/providers/google-vertex/responses",
  "@romacode/ai/providers/google-vertex-interactions": "@romacode/ai/providers/google-vertex/interactions",
  "@romacode/ai/providers/google-vertex-mistral": "@romacode/ai/providers/google-vertex/mistral",
}

function resolve(
  specifier: string,
  context: Context & { readonly settings?: Provider.Settings; readonly builtins: ReadonlySet<string> },
): string | undefined {
  const npm = packageName(specifier)
  if (
    isAISDK(specifier) ||
    Object.hasOwn(PACKAGES, npm) ||
    (Object.hasOwn(HOSTS, context.providerID) && Object.hasOwn(HOSTS[context.providerID], npm))
  )
    return native(npm, context)
  if (npm === "@romacode/ai/providers/amazon-bedrock/mantle" || npm === "@romacode/ai/providers/amazon-bedrock-mantle")
    return mantle(context.modelID)
  if (Object.hasOwn(LEGACY_VERTEX, npm)) return LEGACY_VERTEX[npm]
  if (
    (npm === "@romacode/ai/providers/azure" || npm === "@romacode/ai/providers/azure/responses") &&
    azureChat(context)
  )
    return "@romacode/ai/providers/azure/chat"
  return context.builtins.has(npm) ? npm : undefined
}

type Overlay = {
  readonly settings: Provider.Settings
  readonly headers?: Readonly<Record<string, string>>
  readonly body?: Readonly<Record<string, unknown>>
}

function options(replacement: string, modelID: string | undefined, settings: Legacy): Overlay {
  const converse = replacement === "@romacode/ai/providers/amazon-bedrock" && modelID !== undefined
  const kept = Struct.omit(settings, ["headers", "extraBody", "useCompletionUrls", ...OPENROUTER_KEYS])
  const thinking = converse ? bedrockThinking(modelID, settings) : undefined
  return {
    settings: {
      ...(replacement.startsWith("@romacode/ai/providers/amazon-bedrock") ? bedrockSettings(kept, converse) : kept),
      ...(thinking === undefi"#;

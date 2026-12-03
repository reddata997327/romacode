//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/alibaba.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Struct } from "effect"
//   import type { ProviderPackage } from "../provider-package.js"
//   import { AlibabaChat } from "../protocols/alibaba-chat.js"
//   import { AlibabaImages } from "../protocols/alibaba-images.js"
//   import { OpenAIEmbeddings } from "../protocols/openai-embeddings.js"
//   import { AlibabaMessages } from "../protocols/alibaba-messages.js"
//   import { AlibabaResponses } from "../protocols/alibaba-responses.js"
//   import { AuthOptions, type AtLeastOne, type ProviderAuthOption } from "../route/auth-options.js"
//   import { Route } from "../route/client.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import { Framing } from "../route/framing.js"
//   import { MediaRoute } from "../route/media.js"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const id_SOURCE: &str = r#"ProviderID.make("alibaba")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Region = String /* | "ap-southeast-1"
  | "cn-beijing"
  | "cn-hongkong"
  | "us-east-1"
  | "eu-central-1"
  | "ap-northeast-1"
  | (string & {}) */; // original: type Region = | "ap-southeast-1"
  | "cn-beijing"
  | "cn-hongkong"
  | "us-east-1"
  | "eu-central-1"
  | "ap-northeast-1"
  | (string & {})
pub type ChatOptionsInput = String /* AlibabaChat.OptionsInput */; // original: type ChatOptionsInput = AlibabaChat.OptionsInput
pub type MessagesOptionsInput = String /* AlibabaMessages.OptionsInput */; // original: type MessagesOptionsInput = AlibabaMessages.OptionsInput
pub type ResponsesOptionsInput = String /* AlibabaResponses.OptionsInput */; // original: type ResponsesOptionsInput = AlibabaResponses.OptionsInput
pub type Config = String /* Location &
  Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    readonly providerOptions?: ChatOptionsInput | MessagesOptionsInput | ResponsesOptionsInput
  } */; // original: type Config = Location &
  Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    readonly providerOptions?: ChatOptionsInput | MessagesOptionsInput | ResponsesOptionsInput
  }
pub type Settings = String /* ChatOptionsInput> = Location &
  ProviderPackage.Settings &
  Options & {
    readonly apiKey?: string | false
  } */; // original: type Settings = ChatOptionsInput> = Location &
  ProviderPackage.Settings &
  Options & {
    readonly apiKey?: string | false
  }
pub const routes_SOURCE: &str = r#"[chatRoute, messagesRoute, responsesRoute]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const configure_SOURCE: &str = r#"(input: Config) => {
  const { apiKey: _key, auth: _auth, region, workspaceID, baseURL, ...rest } = input
  const host =
    region === undefined
      ? undefined
      : workspaceID === undefined
        ? hosts.get(region)
        : `${workspaceID}.${region}.maas.aliyuncs.com`
  if (baseURL === undefined) {
    if (region === undefined)
      throw new ProviderConfigurationError({ provider: id, message: "Alibaba requires region or baseURL" })
    if (host === undefined)
      throw new ProviderConfigurationError({
        provider: id,
        message: `Alibaba region ${region} requires workspaceID or baseURL`,
      })
  }
  const opts = { ...rest, auth: AuthOptions.bearer(input, ["DASHSCOPE_API_KEY", "ALIBABA_API_KEY"]) }
  const common = { ...opts, endpoint: { baseURL: baseURL ?? `https://${host}/compatible-mode/v1` } }
  const chat = (id: string | ModelID) =>
    chatRoute
      .with(common)
      .model<ChatOptionsInput>({ id, compatibility: AlibabaChat.compatibility, capabilities: AlibabaChat.capabilities })
  const messages = (id: string | ModelID) =>
    messagesRoute
      .with({
        ...opts,
        endpoint: { baseURL: baseURL ?? `https://${host}/apps/anthropic/v1` },
      })
      .model<MessagesOptionsInput>({ id, compatibility: { requireSignature: false } })
  const responses = (id: string | ModelID) => responsesRoute.with(common).model<ResponsesOptionsInput>({ id })
  const media = MediaRoute.deployment({ ...input, baseURL: baseURL ?? `https://${host} ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const provider_SOURCE: &str = r#"{ id, configure }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const model_SOURCE: &str = r#"(id, input) => configure(config(input)).chat(id)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const messagesModel_SOURCE: &str = r#"(id, input) =>
  configure(config(input)).messages(id)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const responsesModel_SOURCE: &str = r#"(
  id,
  input,
) => configure(config(input)).responses(id)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const chat_SOURCE: &str = r#"model"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const messages_SOURCE: &str = r#"messagesModel"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const responses_SOURCE: &str = r#"responsesModel"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const imageModel_SOURCE: &str = r#"(id: string, settings: Settings) => {
  const input = config(settings)
  return configure(input).image(id, input.providerOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const embeddingModel_SOURCE: &str = r#"(id: string, settings: Settings) => {
  const input = config(settings)
  return configure(input).embedding(id, input.providerOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const webSearch_SOURCE: &str = r#"() => hostedTool("web_search", "Search the web with Alibaba's hosted search tool.")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const webExtractor_SOURCE: &str = r#"() => hostedTool("web_extractor", "Extract web page content with Alibaba's hosted tool.")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const codeInterpreter_SOURCE: &str = r#"() => hostedTool("code_interpreter", "Execute code with Alibaba's hosted interpreter.")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { AlibabaImageOptions } from "../protocols/alibaba-images.js"

type Location = AtLeastOne<{
  readonly region: Region
  /** Overrides the selected API's complete base URL, including its version prefix. */
  readonly baseURL: string
}> & { readonly workspaceID?: string }

const hosts = new Map<string, string>([
  ["ap-southeast-1", "dashscope-intl.aliyuncs.com"],
  ["cn-beijing", "dashscope.aliyuncs.com"],
  ["cn-hongkong", "cn-hongkong.dashscope.aliyuncs.com"],
  ["us-east-1", "dashscope-us.aliyuncs.com"],
])
const chatRoute = Route.make({
  id: "alibaba-chat",
  provider: id,
  providerMetadataKey: "alibaba",
  protocol: AlibabaChat.protocol,
  endpoint: Endpoint.path("/chat/completions"),
  framing: Framing.sse,
})
const messagesRoute = Route.make({
  id: "alibaba-messages",
  provider: id,
  providerMetadataKey: "alibaba",
  protocol: AlibabaMessages.protocol,
  endpoint: Endpoint.path("/messages"),
  framing: Framing.sse,
  headers: () => ({ "anthropic-version": "2023-06-01" }),
})
const responsesRoute = Route.make({
  id: "alibaba-responses",
  provider: id,
  providerMetadataKey: "alibaba",
  protocol: AlibabaResponses.protocol,
  endpoint: Endpoint.path("/responses"),
  framing: Framing.sse,
})

function config(input: Settings<Config["providerOptions"]>) {
  const { body, headers, ...rest } = input
  return {
    ...rest,
    http: { headers, body },
    providerOptions: Struct.omit(rest, ["apiKey", "baseURL", "region", "workspaceID"]),
  }
}

function hostedTool(type: "web_search" | "web_extractor" | "code_interpreter", description: string) {
  return ToolDefinition.make({
    name: type,
    description,
    inputSchema: { type: "object", properties: {} },
    native: { alibaba: { type } },
  })
}"#;

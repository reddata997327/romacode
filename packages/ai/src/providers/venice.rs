//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/venice.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ProviderPackage } from "../provider-package.js"
//   import { VeniceChat } from "../protocols/venice-chat.js"
//   import { OpenAIChat } from "../protocols/openai-chat.js"
//   import { OpenResponses } from "../protocols/open-responses.js"
//   import { AuthOptions, type ProviderAuthOption } from "../route/auth-options.js"
//   import { Route } from "../route/client.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import { ProviderID, type ModelID, type RequestOptions } from "../schema/index.js"
//   import type { OpenResponsesProviderOptionsInput } from "./open-responses-options.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const id_SOURCE: &str = r#"ProviderID.make("venice")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ChatOptionsInput = String /* VeniceChat.OptionsInput */; // original: type ChatOptionsInput = VeniceChat.OptionsInput
pub type Config = String /* Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly queryParams?: Readonly<Record<string, string>>
    readonly providerOptions?: ChatOptionsInput | OpenResponsesProviderOptionsInput
  } */; // original: type Config = Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly queryParams?: Readonly<Record<string, string>>
    readonly providerOptions?: ChatOptionsInput | OpenResponsesProviderOptionsInput
  }
pub type Settings = String /* ChatOptionsInput> = ProviderPackage.Settings &
  Options & {
    readonly apiKey?: string | false
    readonly baseURL?: string
    readonly queryParams?: Readonly<Record<string, string>>
  } */; // original: type Settings = ChatOptionsInput> = ProviderPackage.Settings &
  Options & {
    readonly apiKey?: string | false
    readonly baseURL?: string
    readonly queryParams?: Readonly<Record<string, string>>
  }
pub const routes_SOURCE: &str = r#"[route, responsesRoute]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const configure_SOURCE: &str = r#"(input: Config = {}) => {
  const { apiKey: _apiKey, auth: _auth, baseURL: endpoint, queryParams, ...rest } = input
  const options = {
    ...rest,
    endpoint: { baseURL: endpoint ?? baseURL, query: queryParams },
    auth: AuthOptions.bearer(input, "VENICE_API_KEY"),
  }
  const chat = (modelID: string | ModelID) =>
    route.with(options).model<ChatOptionsInput>({
      id: modelID,
      compatibility: VeniceChat.compatibility,
      capabilities: VeniceChat.capabilities,
    })
  const responses = (modelID: string | ModelID) =>
    responsesRoute.with(options).model<OpenResponsesProviderOptionsInput>({ id: modelID })
  return { id, model: chat, chat, responses, configure }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const provider_SOURCE: &str = r#"configure()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const chat_SOURCE: &str = r#"provider.chat"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const responses_SOURCE: &str = r#"provider.responses"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const model_SOURCE: &str = r#"(modelID, settings) =>
  configure(config(settings)).model(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const responsesModel_SOURCE: &str = r#"(modelID, settings) => configure(config(settings)).responses(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const baseURL = "https://api.venice.ai/api/v1"

const route = Route.make({
  id: "venice-chat",
  provider: id,
  providerMetadataKey: "venice",
  protocol: VeniceChat.protocol,
  endpoint: Endpoint.path("/chat/completions", { baseURL }),
  framing: OpenAIChat.framing,
})
const responsesRoute = Route.make({
  id: "venice-responses",
  provider: id,
  providerMetadataKey: "venice",
  protocol: OpenResponses.protocol,
  endpoint: Endpoint.path("/responses", { baseURL }),
  transport: OpenResponses.httpTransport,
  options: { providerOptions: { store: false, include: ["reasoning.encrypted_content"] } },
})
function config({
  apiKey,
  baseURL,
  queryParams,
  body,
  headers,
  ...providerOptions
}: Settings<Config["providerOptions"]> = {}) {
  return {
    apiKey,
    baseURL,
    queryParams,
    http: { headers, body },
    providerOptions,
  }
}"#;

//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/azure.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Auth } from "../route/auth.js"
//   import { AuthOptions, type AtLeastOne, type ProviderAuthOption } from "../route/auth-options.js"
//   import type { Route, CompactionOperations } from "../route/client.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import type { ProviderPackage } from "../provider-package.js"
//   import { MediaRoute } from "../route/media.js"
//   import {
//   import { AnthropicMessages } from "../protocols/anthropic-messages.js"
//   import { OpenAIImages } from "../protocols/openai-images.js"
//   import { OpenAIEmbeddings } from "../protocols/openai-embeddings.js"
//   import * as OpenAIChat from "../protocols/openai-chat.js"
//   import * as OpenAIResponses from "../protocols/openai-responses.js"
//   import { withOpenAIOptions, type OpenAIProviderOptionsInput } from "./openai-options.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const id_SOURCE: &str = r#"ProviderID.make("azure")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Config = String /* AzureURL &
  RequestOptions &
  ProviderAuthOption<"optional"> & {
    readonly apiVersion?: string
    readonly queryParams?: Record<string, string>
    readonly useDeploymentBasedUrls?: boolean
    readonly providerOptions?: OpenAIProviderOptionsInput | AnthropicMessages.ProviderOptionsInput
  } */; // original: type Config = AzureURL &
  RequestOptions &
  ProviderAuthOption<"optional"> & {
    readonly apiVersion?: string
    readonly queryParams?: Record<string, string>
    readonly useDeploymentBasedUrls?: boolean
    readonly providerOptions?: OpenAIProviderOptionsInput | AnthropicMessages.ProviderOptionsInput
  }
pub type Settings = String /* OpenAIProviderOptionsInput> = ProviderPackage.Settings &
  Options &
  AzureURL & {
    readonly apiKey?: string | false
    readonly apiVersion?: string
    readonly queryParams?: Readonly<Record<string, string>>
    readonly useDeploymentBasedUrls?: boolean
  } */; // original: type Settings = OpenAIProviderOptionsInput> = ProviderPackage.Settings &
  Options &
  AzureURL & {
    readonly apiKey?: string | false
    readonly apiVersion?: string
    readonly queryParams?: Readonly<Record<string, string>>
    readonly useDeploymentBasedUrls?: boolean
  }
pub type MessagesSettings = String /* Settings<AnthropicMessages.ProviderOptionsInput> */; // original: type MessagesSettings = Settings<AnthropicMessages.ProviderOptionsInput>
pub const routes_SOURCE: &str = r#"[responsesRoute, chatRoute, messagesRoute]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const configure_SOURCE: &str = r#"(input: Config) => {
  const modelDefaults = defaults(input)

  const responses = (modelID: string | ModelID) =>
    configuredRoute(responsesRoute, input, modelID)
      .with(withOpenAIOptions(modelID, modelDefaults))
      .model<OpenAIProviderOptionsInput>({ id: modelID })

  const chat = (modelID: string | ModelID) =>
    configuredRoute(chatRoute, input, modelID)
      .with(withOpenAIOptions(modelID, modelDefaults))
      .model<OpenAIProviderOptionsInput>({ id: modelID, capabilities: { cache: { affinity: true } } })

  const messages = (modelID: string | ModelID) =>
    messagesRoute
      .with({
        ...modelDefaults,
        auth: auth(input, "x-api-key"),
        endpoint: {
          baseURL: Endpoint.trimBaseUrl(
            input.baseURL ?? `https://${input.resourceName!.trim()}.services.ai.azure.com/anthropic/v1`,
          ),
          query: input.queryParams,
        },
      })
      .model<AnthropicMessages.ProviderOptionsInput>({ id: modelID })

  const image = (modelID: string | ModelID, providerOptions?: ProviderOptions) => {
    const target = endpoint(input, modelID)
    const transport = mergeTransport(input, { http: { query: target.query } })
    const media = MediaRoute.deployment({ ...transport, baseURL: target.baseURL }, auth(input))
    return OpenAIImages.model({ ...media, id: modelID, provider: id, providerOptions })
  }

  const embedding = (modelID: string | ModelID, providerOptions?: ProviderOptions) =>
    OpenAIEmbeddings.route
       ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const provider_SOURCE: &str = r#"{
  id,
  configure,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const responsesModel_SOURCE: &str = r#"(modelID, settings) => configure(config(settings)).responses(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const chatModel_SOURCE: &str = r#"(modelID, settings) =>
  configure(config(settings)).chat(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const messagesModel_SOURCE: &str = r#"(
  modelID,
  settings,
) => configure(config(settings)).messages(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const imageModel_SOURCE: &str = r#"(modelID: string, settings: Settings) => {
  const input = config(settings)
  return configure(input).image(modelID, input.providerOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const embeddingModel_SOURCE: &str = r#"(modelID: string, settings: Settings) => {
  const input = config(settings)
  return configure(input).embedding(modelID, input.providerOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const model_SOURCE: &str = r#"responsesModel"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const responses_SOURCE: &str = r#"responsesModel"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const chat_SOURCE: &str = r#"chatModel"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const routeAuth = Auth.remove("authorization")
const RESPONSES_WEBSOCKET_ROTATE_AFTER_MS = 55 * 60 * 1000

// Azure needs the customer's resource URL; supply either `resourceName`
// (helper builds the URL) or `baseURL` directly.
type AzureURL = AtLeastOne<{ readonly resourceName: string; readonly baseURL: string }>

const resourceBaseURL = (resourceName: string) => `https://${resourceName.trim()}.openai.azure.com/openai`

const responsesRoute = OpenAIResponses.route.with({
  compact: { endpoint: OpenAIResponses.route.compact.endpoint },
  id: "azure-openai-responses",
  provider: id,
  auth: routeAuth,
  transport: OpenAIResponses.channelTransport({
    id: "azure-openai-responses",
    name: "Azure OpenAI Responses",
    rotateAfterMs: RESPONSES_WEBSOCKET_ROTATE_AFTER_MS,
    enabled: (value) => {
      const url = new URL(value)
      return (
        url.protocol === "https:" &&
        url.hostname.endsWith(".openai.azure.com") &&
        url.pathname.endsWith("/openai/v1/responses") &&
        url.searchParams.get("api-version") === "v1"
      )
    },
    url: (value) => {
      const url = new URL(value)
      url.searchParams.delete("api-version")
      return url.toString()
    },
  }),
})

const chatRoute = OpenAIChat.route.with({
  id: "azure-openai-chat",
  provider: id,
  auth: routeAuth,
})

// Claude on Foundry serves Anthropic Messages under the resource's `services.ai.azure.com` host and accepts the
// resource key as `x-api-key`; it rejects `api-key`.
const messagesRoute = AnthropicMessages.route.with({ id: "azure-anthropic-messages", provider: id })

const defaults = (input: Config) => {
  const {
    apiKey: _,
    apiVersion: _apiVersion,
    resourceName: _resourceName,
    useDeploymentBasedUrls: _useDeploymentBasedUrls,
    baseURL: _baseURL,
    queryParams: _queryParams,
    ...rest
  } = input
  if ("auth" in rest) {
    const { auth: _, ...withoutAuth } = rest
    return withoutAuth
  }
  return rest
}

const auth = (input: Config, header = "api-key") => {
  if ("auth" in input && input.auth) return input.auth
  return Auth.remove("authorization").andThen(AuthOptions.apiKey(input, "AZURE_OPENAI_API_KEY", Auth.header(header)))
}

const configuredRoute = <Body, Prepared, Compact extends CompactionOperations | undefined>(
  route: Route<Body, Prepared, Compact>,
  input: Config,
  modelID: string | ModelID,
) =>
  route.with({
    auth: auth(input),
    endpoint: endpoint(input, modelID),
  })

function endpoint(input: Config, modelID: string | ModelID) {
  const baseURL = Endpoint.trimBaseUrl(input.baseURL ?? resourceBaseURL(input.resourceName!))
  const query = { "api-version": input.apiVersion ?? "v1", ...input.queryParams }

  if (input.useDeploymentBasedUrls) return { baseURL: `${baseURL}/deployments/${modelID}`, query }
  if (input.baseURL !== undefined && !new URL(input.baseURL).hostname.endsWith(".openai.azure.com")) {
    return { baseURL, query: input.queryParams }
  }
  return { baseURL: `${baseURL}/v1`, query }
}

const config = ({
  apiKey,
  apiVersion,
  baseURL,
  body,
  headers,
  queryParams,
  resourceName,
  useDeploymentBasedUrls,
  ...providerOptions
}: Settings<Config["providerOptions"]>): Config => {
  const common = {
    apiKey,
    apiVersion,
    http: { headers, body },
    providerOptions,
    queryParams,
    useDeploymentBasedUrls,
  }
  if (baseURL !== undefined) return { ...common, baseURL }
  if (resourceName !== undefined) return { ...common, resourceName }
  throw new ProviderConfigurationError({ provider: id, message: "Azure requires resourceName or baseURL" })
}"#;

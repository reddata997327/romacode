//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/route/endpoint.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { LLMRequest } from "../schema/index.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct EndpointInput {
    pub request: Request,
    pub body: Body,
}
pub type EndpointPart = String /* LLMRequest> = string | ((input: EndpointInput<Body, Request>) => string) */; // original: type EndpointPart = LLMRequest> = string | ((input: EndpointInput<Body, Request>) => string)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Definition {
    pub baseURL: Option<String>,
    pub path: String /* EndpointPart<Body, Request> */,
    pub query: Option<String /* Record<string, string> */>,
}
pub type EndpointPatch = String /* LLMRequest> = Partial<Definition<Body, Request>> */; // original: type EndpointPatch = LLMRequest> = Partial<Definition<Body, Request>>
pub const path_SOURCE: &str = r#"<Body, Request = LLMRequest>(
  value: EndpointPart<Body, Request>,
  options: Omit<Definition<Body, Request>, "path"> = {},
): Definition<Body, Request> => ({
  ...options,
  path: value,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const merge_SOURCE: &str = r#"<Body, Request = LLMRequest>(
  base: Definition<Body, Request>,
  patch: EndpointPatch<Body, Request>,
): Definition<Body, Request> => ({
  ...base,
  ...patch,
  baseURL: patch.baseURL ?? base.baseURL,
  path: patch.path ?? base.path,
  query: patch.query === undefined ? base.query : { ...base.query, ...patch.query },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const trimBaseUrl_SOURCE: &str = r#"(value: string) => value.replace(/\/+$/, "")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const render_SOURCE: &str = r#"<Body, Request = LLMRequest>(
  endpoint: Definition<Body, Request>,
  input: EndpointInput<Body, Request>,
) => {
  const url = new URL(`${trimBaseUrl(endpoint.baseURL ?? "")}${renderPart(endpoint.path, input)}`)
  for (const [key, value] of Object.entries(endpoint.query ?? {})) url.searchParams.set(key, value)
  return url
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Declarative URL construction for one route.
 *
 * `Endpoint` carries URL construction for one route. Routes with a canonical
 * host put `baseURL` here; provider helpers can override it by configuring the
 * route before selecting a model.
 *
 * `path` may be a string or a function of `EndpointInput`, for routes whose
 * URL embeds the model id, region, or another body field (e.g. Bedrock,
 * Gemini). Media routes reuse the same shape with their own request type.
 */


/** Construct an `Endpoint` from a path string or path function. */
const renderPart = <Body, Request>(part: EndpointPart<Body, Request>, input: EndpointInput<Body, Request>) =>
  typeof part === "function" ? part(input) : part"#;

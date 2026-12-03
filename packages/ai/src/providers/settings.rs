//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/settings.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ProviderPackage } from "../provider-package.js"
//   import { AuthOptions, type ProviderAuthOption } from "../route/auth-options.js"
//   import type { Auth } from "../route/auth.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns ).
pub fn toConfig(_settings: Settings) {
    // apiKey: Settings["apiKey"]
    //   baseURL: Settings["baseURL"]
    //   http: { headers?: Settings["headers"]; body?: Settings["body"] } | undefined
    //   providerOptions: { [Key in keyof Settings as Key extends Connection ? never : Key]: Settings[Key] }
}
pub fn toConfig(___apiKey__baseURL__body__headers_____providerOptions____ProviderPackage_Settings_____: String) {
    // return {
    //     apiKey,
    //     baseURL,
    //     http: headers === undefined && body === undefined ? undefined : { headers, body },
    //     providerOptions,
    //   }
}
// Original TypeScript signature (returns Omit<Input, "apiKey" | "auth" | "baseURL"> &).
pub fn bearerRouteDefaults(_input: Input, _envVar: String /* string | ReadonlyArray<string> */, _baseURL: String) {
    // endpoint: { baseURL: string }; auth: Auth.Definition
}
// Original TypeScript signature (returns Omit<Input, "apiKey" | "auth" | "baseURL"> &).
pub fn bearerRouteDefaults(_input: Input, _envVar: String /* string | ReadonlyArray<string> */) {
    // endpoint: { baseURL: string } | undefined; auth: Auth.Definition
}
pub fn bearerRouteDefaults(_input: BearerInput, _envVar: String /* string | ReadonlyArray<string> */, _baseURL: String) {
    // const { apiKey: _apiKey, auth: _auth, baseURL: endpoint, ...defaults } = input
    //   const resolved = endpoint ?? baseURL
    //   return {
    //     ...defaults,
    //     endpoint: resolved === undefined ? undefined : { baseURL: resolved },
    //     auth: AuthOptions.bearer(input, envVar),
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Connection = "apiKey" | "baseURL" | "body" | "headers"

/**
 * Splits flat provider settings into connection config, treating every other key as a provider option.
 * The overload keeps each provider's option keys; a generic rest would type them as `Omit`, which collapses
 * to the `Settings` index signature.
 */



type BearerInput = ProviderAuthOption<"optional"> & { readonly baseURL?: string }

/**
 * Turns provider config into route options with `Authorization: Bearer` auth. The endpoint falls back to
 * `baseURL` when given, otherwise it is left to the route.
 */"#;

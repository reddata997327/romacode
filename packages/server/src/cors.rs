//! Rust counterpart of the TypeScript module `romacode/packages/server/src/cors.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CorsOptions {
    pub cors: Option<String /* ReadonlyArray<string> */>,
}
pub const CorsConfig_SOURCE: &str = r#"Context.Reference<CorsOptions | undefined>("@romacode/ServerCorsConfig", {
  defaultValue: () => undefined,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn isAllowedCorsOrigin(_input: String, _opts: CorsOptions) {
    // if (!input) return true
    //   if (input.startsWith("http://localhost:")) return true
    //   if (input.startsWith("http://127.0.0.1:")) return true
    //   if (input.startsWith("oc://renderer")) return true
    //   if (input === "tauri://localhost" || input === "http://tauri.localhost" || input === "https://tauri.localhost")
    //     return true
    //   if (romacodeOrigin.test(input)) return true
    //   return opts?.cors?.includes(input) ?? false
}
pub fn isAllowedRequestOrigin(_input: String, _host: String, _opts: CorsOptions) {
    // if (!input) return true
    //   if (host && sameHost(input, host)) return true
    //   return isAllowedCorsOrigin(input, opts)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const romacodeOrigin = /^https:\/\/([a-z0-9-]+\.)*romacode\.ai$/





function sameHost(origin: string, host: string) {
  try {
    return new URL(origin).host === host
  } catch {
    return false
  }
}"#;

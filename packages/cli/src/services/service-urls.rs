//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/services/service-urls.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Option } from "effect"
//   import { isIP } from "node:net"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn parseServerURL(_value: String) {
    // const url = new URL(value)
    //   if (!["http:", "https:"].includes(url.protocol) || url.username || url.password || url.search || url.hash)
    //     throw new Error("Invalid server URL")
    //   return url.href.replace(/\/+$/, "")
}
pub const serverURLs_SOURCE: &str = r#"Effect.fnUntraced(function* (
  client: { readonly server: { readonly info: () => Promise<{ readonly urls: ReadonlyArray<string> }> } },
  url: Option.Option<string>,
) {
  if (Option.isSome(url)) return [url.value]
  return (yield* Effect.tryPromise(() => client.server.info())).urls
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn isLoopback(_hostname: String) {
    // const normalized = hostname.replace(/\.$/, "")
    //   if (normalized === "localhost" || normalized.endsWith(".localhost") || normalized === "::1" || normalized === "[::1]")
    //     return true
    //   return isIP(normalized) === 4 && normalized.startsWith("127.")
}

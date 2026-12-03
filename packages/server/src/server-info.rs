//! Rust counterpart of the TypeScript module `romacode/packages/server/src/server-info.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context, Layer } from "effect"
//   import { networkInterfaces } from "node:os"
//   import type { ServerOptions } from "./options"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub fn layer(_urls: String /* () => ReadonlyArray<string> */, _tmp: String, _app: String /* ServerOptions["app"] = {} */) {
    // return Layer.succeed(Service, Service.of({ urls, app, paths: { tmp } }))
}
pub fn connectionURLs(_value: String, _requestedHostname: String) {
    // const url = new URL(value)
    //   const hostname = requestedHostname ?? url.hostname
    //   const family = hostname === "0.0.0.0" ? "IPv4" : hostname === "::" || hostname === "[::]" ? "IPv6" : undefined
    //   if (family === undefined) return [value]
    //
    //   const loopback = new URL(value)
    //   loopback.hostname = family === "IPv6" ? "[::1]" : "127.0.0.1"
    //   return [
    //     ...new Set([
    //       loopback.toString().replace(/\/$/, ""),
    //       ...Object.values(networkInterfaces())
    //         .flatMap((entries) => entries ?? [])
    //         .filter((entry) => !entry.internal && entry.family === family)
    //         .map((entry) => {
    //           const result = new URL(value)
    //           result.hostname = family === "IPv6" ? `[${entry.address}]` : entry.address
    //           return result.toString().replace(/\/$/, "")
    //         }),
    //     ]),
    //   ]
}

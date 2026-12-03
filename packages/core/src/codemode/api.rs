//! Rust counterpart of the TypeScript module `romacode/packages/core/src/codemode/api.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { Context, Effect, Layer } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub fetch: String /* (request: Request) => Effect.Effect<Response, Error> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const unavailable_SOURCE: &str = r#"failing("romacode:// URLs are unavailable in this environment.")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const disabled_SOURCE: &str = r#"failing(
  'romacode:// URLs are off. In a local or dev build, enable them with ROMACODE_FLAGS=romacode_api or "experimental": { "romacode_api": true }.',
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeGlobalNode({
  service: Service,
  layer: Layer.succeed(Service, unavailable),
  deps: [],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn path(_raw: String, _sessionID: String) {
    // const parsed = URL.parse(raw)
    //   if (!parsed || !raw.startsWith("romacode:///") || !parsed.pathname.startsWith("/api/"))
    //     return Effect.fail(
    //       new TypeError(`Invalid romacode URI "${raw}": use romacode:///api/..., for example "romacode:///api/session".`),
    //     )
    //   const pathname = parsed.pathname.replace(/^\/api\/session\/current(?=\/|$)/, `/api/session/${sessionID}`)
    //   return Effect.succeed(`${pathname}${parsed.search}`)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Sends a Code Mode `romacode://` request to this process's Romacode API. The server provides the real one. */


const failing = (message: string): Interface => ({ fetch: () => Effect.fail(new Error(message)) })

/**
 * The API path and query an `romacode:///api/...` URL names, with `/api/session/current` naming the calling session.
 * Only that form is accepted: no host (which keeps `romacode://<host>/` free for reaching another server later) and
 * nothing outside `/api/`.
 */"#;

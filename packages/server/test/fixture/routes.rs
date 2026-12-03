//! Rust counterpart of the TypeScript module `romacode/packages/server/test/fixture/routes.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { LocationServiceMap } from "@romacode/core/location-service-map"
//   import { Plugin } from "@romacode/core/plugin"
//   import { Location } from "@romacode/schema/location"
//   import { AbsolutePath } from "@romacode/schema/schema"
//   import type { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Context, Effect, Layer } from "effect"
//   import { HttpEffect, HttpRouter, HttpServer } from "effect/http"
//   import type { ServerOptions } from "../../src/options"
//   import { createRoutes } from "../../src/routes"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const pluginsLoaded_SOURCE: &str = r#"(context: Context.Context<LocationServiceMap.Service>, directory: string) =>
  Plugin.awaitActivation.pipe(
    Effect.provide(
      Context.get(context, LocationServiceMap.Service).get(
        Location.Ref.make({ directory: AbsolutePath.make(directory) }),
      ),
    ),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const serveRoutes_SOURCE: &str = r#"Effect.fnUntraced(function* (
  options: ServerOptions,
  overrides: LayerNode.Replacements = [],
) {
  const context = yield* Layer.build(
    createRoutes(options, () => [], overrides).pipe(Layer.provide(HttpServer.layerServices)),
  )
  const handler = Context.get(context, HttpRouter.HttpRouter).asHttpEffect().pipe(HttpEffect.toWebHandlerWith(context))
  return {
    context,
    handler,
    fetch: (input: string | URL, init?: RequestInit) => handler(new Request(input, init)),
    pluginsLoaded: (directory: string) => pluginsLoaded(context, directory),
  }
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The server never waits for a Location's plugins to load. A test that sets up a Location does, so it can
// exercise plugin-provided entries without polling.
// Serves the routes in this process so the test can reach the Location's plugins."#;

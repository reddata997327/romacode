//! Rust counterpart of the TypeScript module `romacode/packages/sdk/src/internal/instances.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Instance } from "@romacode/core/instance"
//   import { LocationServiceMap } from "@romacode/core/location-service-map"
//   import { Plugin } from "@romacode/core/plugin"
//   import type { InstancePlugins } from "@romacode/core/plugin/instance"
//   import type { Session } from "@romacode/schema/session"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { Context, Effect, Layer, Scope } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Configuration {
    pub plugins: String /* InstancePlugins.List */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    pub key: String /* (session: Session.Info) => string */,
    pub configure: String /* (key: string) => Effect.Effect<Configura */,
}
// Original TypeScript signature (returns Options).
pub fn provide(_options: String /* Options<R> */, _context: String /* Context.Context<R> */) {
    // return {
    //     key: options.key,
    //     // The ambient side wins the merge, so the instance Scope owns configured resources rather than the
    //     // build Scope that was captured alongside the services.
    //     configure: (key) =>
    //       options
    //         .configure(key)
    //         .pipe(Effect.updateContext((ambient: Context.Context<Scope.Scope>) => Context.merge(context, ambient))),
    //   }
}
pub fn node(_options: Options) {
    // return makeGlobalNode({
    //     service: Instance.Service,
    //     layer: layer(options),
    //     deps: [LocationServiceMap.node],
    //   })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"ion, unknown, R | Scope.Scope>
}

/** Closes `configure` over services captured where the SDK entrypoint was built; the host graph has none of its own. */


/** Replaces the host's `Instance.node` with per-session instances backed by the host's `LocationServiceMap`. */


function layer(options: Options) {
  return Layer.effect(
    Instance.Service,
    Effect.gen(function* () {
      const locations = yield* LocationServiceMap.Service
      if (!locations.instances)
        return yield* Effect.die(new Error("SdkInstances needs the host's own LocationServiceMap"))
      // Private instances live in the host's map, so they share its Location lifecycle and close before Stage-1
      // globals. They read this selector and the map from the host context and never retain their Layer scopes;
      // retaining the selector would block its shutdown on its own entries.
      const instances = yield* locations.instances((ref, key, host) =>
        Layer.unwrap(
          Effect.gen(function* () {
            const configuration = yield* options.configure(key).pipe(Effect.orDie)
            return Instance.layer(ref, { plugins: configuration.plugins, host }).pipe(
              Layer.tap((context) =>
                Effect.gen(function* () {
                  const plugins = yield* Plugin.Service
                  yield* plugins.awaitActivation
                  // Covers setup failures and IDs colliding with host plugins; Core reports both in the inventory.
                  const failed = (yield* plugins.list()).filter(
                    (plugin) =>
                      plugin.state.status === "failed" &&
                      configuration.plugins.some((configured) => configured.id === plugin.id),
                  )
                  if (failed.length > 0)
                    yield* Effect.die(
                      new Error(`Instance plugin setup failed: ${failed.map((plugin) => plugin.id).join(", ")}`),
                    )
                }).pipe(Effect.provide(context)),
              ),
            )
          }),
        ),
      )
      return Instance.Service.of({
        provide: (session) => Effect.provide(instances.get(session.location, options.key(session))),
        live: (session) => instances.has(session.location, options.key(session)),
      })
    }),
  )
}"#;

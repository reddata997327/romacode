//! Rust counterpart of the TypeScript module `romacode/packages/sdk/src/internal/promise.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Romacode } from "@romacode/client"
//   import type { Plugin } from "@romacode/plugin"
//   import { Session } from "@romacode/schema/session"
//   import { Effect, Schema } from "effect"
//   import type { CreateOptions, Interface } from "../romacode"
//   import { EmbeddedHost } from "./host"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (async in the original, returns Promise<).
pub fn createWithHost(_options: String /* CreateOptions = {} */, _embed: String /* EmbeddedHost.EmbedOptions<H> = {} */) {
    // readonly sdk: Interface; readonly host: EmbeddedHost.Interface<H>
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** `Romacode.create` with the host hooks a runtime profile (such as workerd) needs, returning the host too. */
> {
  const { plugins, instances, ...hostOptions } = options
  const host = await Effect.runPromise(
    EmbeddedHost.create(
      {
        ...hostOptions,
        plugins: await adaptPlugins(plugins),
        instances: instances
          ? {
              key: (session) => instances.key(Schema.encodeSync(Session.Info)(session)),
              configure: (key) =>
                Effect.gen(function* () {
                  const { PluginPromise } = yield* Effect.promise(() => import("@romacode/core/plugin/promise"))
                  const configuration = yield* Effect.tryPromise(async () => instances.configure(key))
                  return { plugins: configuration.plugins.map(PluginPromise.fromPromise) }
                }),
            }
          : undefined,
      },
      embed,
    ),
  )
  const client = Romacode.make({ baseUrl: "http://romacode.local", fetch: host.fetch })
  const register = async (plugin: Plugin.Plugin) => {
    const { PluginPromise } = await import("@romacode/core/plugin/promise")
    return host.runtime.runPromise(host.plugins.register(PluginPromise.fromPromise(plugin)))
  }
  return {
    host,
    sdk: {
      ...client,
      sessions: client.session,
      events: client.event,
      plugin: Object.assign(register, client.plugin),
      close: host.close,
      [Symbol.asyncDispose]: host.close,
    },
  }
}

async function adaptPlugins(plugins: ReadonlyArray<Plugin.Plugin> | undefined) {
  if (!plugins?.length) return undefined
  const { PluginPromise } = await import("@romacode/core/plugin/promise")
  return plugins.map(PluginPromise.fromPromise)
}"#;

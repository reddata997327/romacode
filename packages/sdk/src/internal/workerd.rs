//! Rust counterpart of the TypeScript module `romacode/packages/sdk/src/internal/workerd.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Config } from "@romacode/schema/config"
//   import { ServerWorkerd } from "@romacode/server/workerd"
//   import type { EmbeddedHost } from "./host"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Configuration = String /* Omit<typeof Config.Info.Encoded, "plugins"> */; // original: type Configuration = Omit<typeof Config.Info.Encoded, "plugins">
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    pub config: Option<Configuration>,
}
// Original TypeScript signature (returns EmbeddedHost.Profile<ServerWorkerd.Handler>).
pub fn make(_options: Options) {
    // const server: ServerWorkerd.Options = {
    //     ...options,
    //     // Named like every other embedded host unless the embedder names it.
    //     app: { ...options.app, name: options.app?.name ?? "sdk" },
    //     config: options.config === undefined ? undefined : { content: JSON.stringify(options.config) },
    //   }
    //   return {
    //     routes: (overrides) => ServerWorkerd.routes(server, overrides),
    //     serve: (context) => ServerWorkerd.serve(context, server),
    //     password: options.password,
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { ImageLimits, ImageResizer, ImageResizerInput, ImageResizerOutput } from "@romacode/server/workerd"
export type { Hibernation } from "@romacode/server/workerd-machine-link"



/** The host profile serving `ServerWorkerd`'s routes and handler, so the SDK and the server boot workerd one way. */"#;

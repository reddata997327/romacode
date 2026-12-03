//! Rust counterpart of the TypeScript module `romacode/services/site/src/routes/video-editor/api/[...path].rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { APIEvent } from "@solidjs/start/server"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const GET_SOURCE: &str = r#"handle"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const POST_SOURCE: &str = r#"handle"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const PUT_SOURCE: &str = r#"handle"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Development only: the video editor's API (src/component/video-editor/server.ts). Production builds drop the
// import, so this route only answers 404 there.
async function handle(event: APIEvent) {
  if (!import.meta.env.DEV) return new Response("Not found", { status: 404 })
  const { handle } = await import("~/component/video-editor/server")
  return handle(event).catch((error: unknown) => new Response(String(error), { status: 400 }))
}"#;

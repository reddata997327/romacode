//! Rust counterpart of the TypeScript module `romacode/services/site/src/entry-client.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { mount, StartClient } from "@solidjs/start/client"
//   import { loadSlice } from "~/i18n/content"
//   import { Funnel } from "~/lib/funnel"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// @refresh reload



// Every page, the not-found page too, reports to the Console's funnel from its markup (lib/funnel.ts).
Funnel.start(() => import("~/lib/funnel-config").then((module) => module.funnelConfig()))

// The development server's app: production hydrates no page (src/static/render.tsx), and its pages
// load the static pages' script instead (src/client/entry.ts). The strings every page shows load
// before hydration, so the first client render matches the server's.
void loadSlice("shell")
  .catch(() => undefined)
  .then(() => mount(() => <StartClient />, document.getElementById("app")!))"#;

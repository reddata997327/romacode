//! Rust counterpart of the TypeScript module `romacode/services/site/textjs/src/lite.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { initYoga } from "@textjs/core"
//   import { createHostInput } from "@textjs/app/experimental"
//   import { renderToConsole } from "@textjs/react"
//   import { EmbeddedRomacode } from "../.upstream/romacode-console/embed"
//   import { createDemoClient } from "../.upstream/romacode-console/lib/demo"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// (translation of export `start` fell back to source preservation: ';')
pub const START_ORIGINAL: &str = r#"export async function start(options: { away?: () => boolean;"#;

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// romacode.try(): Romacode Lite, the Romacode TUI built with Text.js, in sandbox mode. Its
// in-memory backend scripts the agent, so nothing runs and nothing is installed. The source comes
// from reddata997327/textjs (apps/romacode-console) at the commit script/build.ts pins. The site also
// starts it on its own when a visitor opens DevTools (src/lib/console-api.ts).

// Text.js 1.6 fetches Yoga's WebAssembly instead of carrying it inline. The build names the file
// after its contents (script/build.ts), and Bun doesn't resolve the loader's default
// `new URL("@textjs/core/yoga.wasm", import.meta.url)`, so load it from next to the chunks.
declare const __TEXTJS_YOGA__: string

 onExit?: () => void } = {}) {
  await initYoga({ wasm: new URL(__TEXTJS_YOGA__, import.meta.url) })
  // Keys reach the app only once the visitor clicks the page to come back from DevTools, and never
  // while they type in one of its fields, so the site's own shortcuts keep working until then.
  // `away` covers the visitor who came back while Lite downloaded: they left the page before it
  // started listening, so its next press is the click back from DevTools.
  const input = createHostInput({ away: options.away?.() })
  const stop = () => {
    root.unmount()
    input.dispose()
  }
  const exit = () => {
    stop()
    options.onExit?.()
  }
  // The app sets its own theme (Romacode dark), like the native TUI.
  const root = await renderToConsole(<EmbeddedRomacode client={createDemoClient()} onExit={exit} />, {
    responsive: true,
    input: input.engine,
  })
  return { stop }
}"#;

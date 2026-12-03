//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/crates/plugin/examples/script/hello/init.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { click, define, show, span, text } from "romacode:plugin"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The quick start: a command in the palette and as `/hello`, and a line in the home footer that runs it.

export default define((setup) => {
  // A command in the palette and as `/hello`.
  setup.command({ name: "hello.greet", title: "Say hello", slash: "hello", palette: true }, (host) => {
    host.toast({ variant: "success", message: "Hello from a plugin" })
  })
  // A line at the end of the home screen's footer; a click runs the command.
  setup.slot({ path: "home.footer" }, () =>
    show(text([span("hello", { fg: "text.muted" })], { on_click: click("hello.greet") })),
  )
})"#;

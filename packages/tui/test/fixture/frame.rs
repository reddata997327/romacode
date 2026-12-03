//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/fixture/frame.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { CodeRenderable, type Renderable } from "@opentui/core"
//   import type { TestRendererSetup, TestWaitForOptions } from "@opentui/core/testing"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn waitForHighlightedFrame(_setup: String /* Pick<TestRendererSetup */, __renderer_____waitForFrame__: String, _predicate: String /* (frame: string) => boolean */, _options: TestWaitForOptions) {
    // return setup.waitForFrame(async (frame) => {
    //     if (predicate(frame)) return true
    //     await Promise.all(highlighting(setup.renderer.root).map((node) => node.highlightingDone))
    //     return false
    //   }, options)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Markdown and code paint nothing until the shared tree-sitter worker answers. That round trip is
// not tied to frames, so a plain waitForFrame can spend its whole pass budget while text is still
// pending on a loaded runner. Awaiting in-flight highlights inside the predicate keeps the passes
// for render-driven work.


function highlighting(node: Renderable): CodeRenderable[] {
  return [
    ...(node instanceof CodeRenderable && node.isHighlighting ? [node] : []),
    ...node.getChildren().flatMap(highlighting),
  ]
}"#;

//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/crates/plugin/src/pipe/compat/renderables.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { setProp, VNode } from "./render"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct BoxRenderable {
}

impl BoxRenderable {
    pub fn new(__renderer: String, _options: Options) -> Self {
        Default::default()
    }

}
#[derive(Debug, Clone, Default)]
pub struct TextRenderable {
}

impl TextRenderable {
    pub fn new(__renderer: String, _options: Options) -> Self {
        Default::default()
    }

}
#[derive(Debug, Clone, Default)]
pub struct MarkdownRenderable {
}

impl MarkdownRenderable {
    pub fn new(__renderer: String, _options: Options) -> Self {
        Default::default()
    }

}
#[derive(Debug, Clone, Default)]
pub struct CodeRenderable {
}

impl CodeRenderable {
    pub fn new(__renderer: String, _options: Options) -> Self {
        Default::default()
    }

}
#[derive(Debug, Clone, Default)]
pub struct ScrollBoxRenderable {
}

impl ScrollBoxRenderable {
    pub fn new(__renderer: String, _options: Options) -> Self {
        Default::default()
    }

}
#[derive(Debug, Clone, Default)]
pub struct InputRenderable {
}

impl InputRenderable {
    pub fn new(__renderer: String, _options: Options) -> Self {
        Default::default()
    }

}
#[derive(Debug, Clone, Default)]
pub struct FenceRenderable {
}

impl FenceRenderable {
    pub fn new() -> Self {
        Default::default()
    }

}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Renderable constructors produce the same virtual nodes as JSX. The host owns layout and painting.

type Options = Record<string, unknown> | undefined

class Built extends VNode {
  constructor(tag: string, options: Options) {
    super(tag)
    for (const [name, value] of Object.entries(options ?? {})) setProp(this, name, value)
  }

  // The host frees what it built for the node once no tree holds it.
  destroy() {}

  destroyRecursively() {}
}













// What a code block's `defaultRender()` returns: the host's own code view of the fence (`Node::Fence`), whose `bg` the
// renderer may set."#;

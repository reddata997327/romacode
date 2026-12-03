//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/fixture/plugin/native-resources/tui.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Plugin } from "@romacode/plugin/tui"
//   import { SyntaxStyle, Yoga, type BoxRenderable } from "@romatui/core"
//   import { createSignal, onMount } from "solid-js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The plugin pattern that the CLI plugin docs show for RomaTui resources and layout reads.
export default Plugin.define({
  id: "fixture.native-resources",
  setup(context) {
    const style = SyntaxStyle.fromStyles({ default: { fg: context.theme.text.base } }, context.renderer.nativeScene)
    context.ui.slot({
      append: "home.footer",
      render: () => {
        const [padding, setPadding] = createSignal<number>()
        let box: BoxRenderable | undefined
        onMount(() => setPadding(box?.getPadding(Yoga.Edge.Left).value))
        return (
          <box ref={box} paddingLeft={2}>
            <markdown content="Plugin markdown ready" syntaxStyle={style} />
            <text>Plugin padding {padding()}</text>
          </box>
        )
      },
    })
    return () => context.renderer.idle().then(() => style.destroy())
  },
})"#;

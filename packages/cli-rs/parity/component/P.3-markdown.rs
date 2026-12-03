//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/component/P.3-markdown.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createMarkdownCodeBlockRenderer } from "@romatui/core"
//   import { useRenderer } from "@romatui/solid"
//   import { useTheme, useThemes } from "../../../tui/src/context/theme"
//   import { createMermaidCodeBlockRenderer } from "../../../merman/src/markdown"
//   import { resolveRomacodeDiagramPalette } from "../../../merman/src/palette"
//   import { renderComponent } from "../lib/component"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @romatui/solid */
// P-COMP for P.3: `TextPart`'s <markdown> (routes/session/message-parts.tsx) with the `romacode.merman` plugin's
// code-block renderer, as the TUI registers it, over a message with a flowchart and a sequence diagram fence.
// crates/mermaid/tests/all/markdown.rs compares romacode_ui::markdown with the Mermaid plugin's renderer against it.






const corpus: Record<string, string> = await Bun.file(new URL("../fixtures/P.3/message.json", import.meta.url)).json()

function TextPart(props: { text: string }) {
  const theme = useTheme()
  const { currentSyntax: syntax } = useThemes()
  const renderer = useRenderer()
  const renderBlock = createMarkdownCodeBlockRenderer({
    mermaid: createMermaidCodeBlockRenderer(renderer, () => ({
      colors: resolveRomacodeDiagramPalette(theme as Parameters<typeof resolveRomacodeDiagramPalette>[0], "dark"),
    })),
  })
  return (
    <box paddingLeft={3} flexShrink={0}>
      <markdown
        syntaxStyle={syntax()}
        content={props.text.trim()}
        streaming={false}
        tableOptions={{ style: "grid", cellPaddingX: 1, borderColor: theme.border.base }}
        conceal={true}
        fg={theme.markdown.text}
        bg={theme.background.base}
        renderBlock={renderBlock}
      />
    </box>
  )
}

await renderComponent({
  fixture: "P.3/markdown",
  width: 80,
  height: 30,
  element: () => <TextPart text={corpus.message!} />,
  ready: (frame) => frame.includes("After the diagrams."),
})"#;

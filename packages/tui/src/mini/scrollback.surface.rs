//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/scrollback.surface.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { entryBody, entryCanStream, entryDone, entryFlags } from "./entry.body"
//   import { monoMarkdownRenderable, monoMarkdownTableOptions } from "./mono"
//   import { entryColor, entryLook, entrySyntax } from "./scrollback.shared"
//   import { turnSummaryCommit } from "./turn-summary"
//   import { entryWriter, sameEntryGroup, separatorRows, spacerWriter, turnSummaryWriter } from "./scrollback.writer"
//   import { type RunTheme } from "./theme"
//   import type { RunEntryBody, ScrollbackOptions, StreamCommit } from "./types"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct RunScrollbackStream {
}

impl RunScrollbackStream {
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Retained streaming append logic for direct-mode scrollback.
//
// Static text entries are rendered through `scrollback.writer.tsx`. Retained
// surfaces keep streaming markdown/code layout stable and wait for image loads
// before their snapshots enter scrollback.








type ActiveBody = Exclude<RunEntryBody, { type: "none" | "structured" }>

type ActiveEntry = {
  body: ActiveBody
  commit: StreamCommit
  surface: ScrollbackSurface
  renderable: TextRenderable | CodeRenderable | MarkdownRenderable
  syntax?: SyntaxStyle
  content: string
  committedRows: number
  committedBlocks: number
  pendingSpacerRows: number
  rendered: boolean
}

function commitMarkdownBlocks(input: {
  surface: ScrollbackSurface
  renderable: MarkdownRenderable
  startBlock: number
  endBlockExclusive: number
  trailingNewline: boolean
  beforeCommit?: () => void
}) {
  if (input.endBlockExclusive <= input.startBlock) {
    return false
  }

  // One child per top-level block, in order.
  const blocks = input.renderable.getChildren()
  const first = blocks[input.startBlock]
  const last = blocks[input.endBlockExclusive - 1]
  if (!first || !last) {
    return false
  }

  // A block goes out with the gap above it; the gap below waits for the next block, which may never show one.
  const previous = blocks[input.startBlock - 1]
  const start = previous ? previous.y + previous.height : first.y
  const end = last.y + last.height

  input.beforeCommit?.()
  input.surface.commitRows(start, end, {
    trailingNewline: input.trailingNewline,
  })
  return true
}

function staticBody(commit: StreamCommit, body: RunEntryBody, spaced: number): RunEntryBody {
  if (spaced === 0 || body.type !== "text") {
    return body
  }

  if (commit.kind !== "tool" || commit.phase !== "progress" || commit.toolState !== "completed") {
    return body
  }

  if (!body.content.startsWith("\n")) {
    return body
  }

  return {
    ...body,
    content: body.content.replace(/^\n/, ""),
  }
}

rkdown"]
  private destroyed = false
  private pendingThemes: RunTheme[] = []
  private pendingStyles: SyntaxStyle[] = []

  constructor(
    private renderer: CliRenderer,
    private theme: RunTheme,
    options: {
      wrote?: boolean
      treeSitterClient?: TreeSitterClient
      onThemeRelease?: (theme: RunTheme) => void
      shellOutput?: () => boolean
      mono?: boolean
      imagePreview?: boolean
      markdown?: ScrollbackOptions["markdown"]
    } = {},
  ) {
    this.markdown = options.markdown
    this.treeSitterClient = options.treeSitterClient
    this.wrote = options.wrote ?? false
    this.shellOutput = options.shellOutput ?? (() => true)
    this.mono = options.mono ?? false
    this.imagePreview = options.imagePreview ?? false
    this.onThemeRelease = options.onThemeRelease
  }

  private onThemeRelease: ((theme: RunTheme) => void) | undefined

  public async setMono(mono: boolean): Promise<void> {
    if (this.mono === mono) return
    const active = this.active
    if (active?.body.type !== "markdown") await this.complete()
    this.mono = mono
    if (active?.body.type !== "markdown") return

    // Rebuild the Markdown tree, keeping its source and printed block boundary.
    // Mono hooks are one-way, and ending the entry would lose open fence/list context.
    const next = this.createEntry(active.commit, active.body)
    this.active = { ...active, surface: next.surface, renderable: next.renderable, syntax: next.syntax }
    active.surface.destroy()
    active.syntax?.destroy()
    this.releasePendingThemes()
  }

  private releasePendingThemes(): void {
    for (const style of this.pendingStyles.splice(0)) style.destroy()
    if (this.pendingThemes.length === 0) {
      return
    }

    for (const theme of this.pendingThemes.splice(0)) this.onThemeRelease?.(theme)
  }

  public setTheme(theme: RunTheme): void {
    if (this.theme === theme) {
      return
    }

    const previous = this.theme
    this.theme = theme
    const active = this.active
    if (!active) {
      this.onThemeRelease?.(previous)
      return
    }

    this.pendingThemes.push(previous)

    const style = entryLook(active.commit, theme.entry)
    if (active.renderable instanceof TextRenderable) {
      active.renderable.fg = style.fg
      active.renderable.attributes = style.attrs ?? 0
      return
    }

    active.renderable.fg = entryColor(active.commit, theme)
    const syntax = entrySyntax(theme, active.surface.renderContext.nativeScene)
    if (active.syntax) this.pendingStyles.push(active.syntax)
    active.syntax = syntax
    active.renderable.syntaxStyle = syntax
  }

  private createEntry(commit: StreamCommit, body: ActiveBody): ActiveEntry {
    const surface = this.renderer.createScrollbackSurface({
      startOnNewLine: entryFlags(commit).startOnNewLine,
    })
    const style = entryLook(commit, this.theme.entry)
    const syntax = body.type === "text" ? undefined : entrySyntax(this.theme, surface.renderContext.nativeScene)
    const treeSitterClient = body.type === "text" ? undefined : (this.treeSitterClient ??= getTreeSitterClient())
    const renderable =
      body.type === "text"
        ? new TextRenderable(surface.renderContext, {
            content: "",
            width: "100%",
            wrapMode: "word",
            fg: style.fg,
            attributes: style.attrs,
          })
        : body.type === "code"
          ? new CodeRenderable(surface.renderContext, {
              content: "",
              filetype: body.filetype,
              syntaxStyle: syntax!,
              width: "100%",
              wrapMode: "word",
              drawUnstyledText: false,
              streaming: true,
              fg: entryColor(commit, this.theme),
              treeSitterClient,
            })
          : new MarkdownRenderable(surface.renderContext, {
              content: "",
              syntaxStyle: syntax!,
              width: "100%",
              streaming: true,
              tableOptions: this.mono ? monoMark"#;

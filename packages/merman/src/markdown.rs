//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/markdown.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { MermaidSyntaxError } from "./diagnostics.js"
//   import type { RomacodeDiagramPalette } from "./palette.js"
//   import { DiagramCanvasSizeError } from "./core/canvas.js"
//   import { detectMermaidDiagram } from "./detect.js"
//   import { drawFlowchartDiagramGrid } from "./flowchart/drawing.js"
//   import { parseMermaidFlowchartDiagram } from "./flowchart/parser.js"
//   import { renderGridStyledText, resolveFlowchartStyleColors } from "./flowchart/style.js"
//   import { drawGanttDiagramGrid } from "./gantt/drawing.js"
//   import { parseMermaidGanttDiagram } from "./gantt/parser.js"
//   import { renderGanttGridStyledText } from "./gantt/render-grid.js"
//   import { resolveGanttStyleColors } from "./gantt/style.js"
//   import type { GanttDiagramRenderOptions } from "./gantt/types.js"
//   import { drawGitGraphDiagramGrid } from "./gitgraph/drawing.js"
//   import { parseMermaidGitGraphDiagram } from "./gitgraph/parser.js"
//   import { renderGitGraphGridStyledText } from "./gitgraph/render-grid.js"
//   import { resolveGitGraphStyleColors } from "./gitgraph/style.js"
//   import { drawSequenceDiagramGrid } from "./sequence/drawing.js"
//   import { parseMermaidSequenceDiagram } from "./sequence/parser.js"
//   import { renderSequenceGridStyledText } from "./sequence/render-grid.js"
//   import { resolveSequenceStyleColors } from "./sequence/style.js"
//   import { drawStateDiagramGrid } from "./state/drawing.js"
//   import { parseMermaidStateDiagram } from "./state/parser.js"
//   import { renderStateGridStyledText } from "./state/render-grid.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MermaidMarkdownRendererOptions {
    pub compact: Option<bool>,
    pub layoutMaxWidth: Option<f64>,
    pub gantt: Option<String /* Omit<GanttDiagramRenderOptions, "layoutMaxWidth"> */>,
    pub colors: Option<String /* Partial<Record<keyof RomacodeDiagramPalette, ColorInput>> */>,
}
// Original TypeScript signature (returns NonNullable<MarkdownOptions["renderBlock"]>).
pub fn createMermaidMarkdownRenderer(_ctx: RenderContext, _input: String /* MermaidMarkdownRendererOptions | (() => MermaidMarkdownRendererOptions) = {} */) {
    // return createMarkdownCodeBlockRenderer({ mermaid: createMermaidCodeBlockRenderer(ctx, input) })!
}
// Original TypeScript signature (returns MarkdownCodeBlockRenderer).
pub fn createMermaidCodeBlockRenderer(_ctx: RenderContext, _input: String /* MermaidMarkdownRendererOptions | (() => MermaidMarkdownRendererOptions) = {} */) {
    // const lastGood = new Map<string, PreparedDiagram>()
    //   return (token, context) => {
    //     const kind = detectMermaidDiagram(token.text)
    //     if (!kind) return undefined
    //     // RomaTui's default block ID is the stable identity available for this fence across st
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type DiagramKind = NonNullable<ReturnType<typeof detectMermaidDiagram>>

interface PreparedDiagram {
  readonly kind: DiagramKind
  readonly source: string
  readonly text: StyledText
  readonly height: number
}



function color(value: ColorInput | undefined): RGBA | undefined {
  return value === undefined ? undefined : parseColor(value)
}

class StaticDiagramRenderable extends TextRenderable {
  constructor(ctx: RenderContext, prepared: PreparedDiagram) {
    super(ctx, {
      content: prepared.text,
      width: "100%",
      height: prepared.height,
      wrapMode: "none",
      selectable: false,
      marginTop: 1,
    })
    let dragX: number | undefined
    this.onMouseDown = (event: MouseEvent) => {
      if (event.button !== 0) return
      ctx.clearSelection()
      dragX = event.x
      event.preventDefault()
      event.stopPropagation()
    }
    this.onMouseDrag = (event: MouseEvent) => {
      event.preventDefault()
      event.stopPropagation()
      if (dragX === undefined) return
      const dx = event.x - dragX
      dragX = event.x
      if (dx) this.scrollX -= dx
    }
    this.onMouseDragEnd = (event: MouseEvent) => {
      dragX = undefined
      event.preventDefault()
      event.stopPropagation()
    }
    this.onMouseUp = (event: MouseEvent) => {
      if (event.button !== 0) return
      dragX = undefined
      event.preventDefault()
      event.stopPropagation()
    }
    this.onMouseScroll = (event: MouseEvent) => {
      const scroll = event.scroll
      if (!scroll || (scroll.direction !== "left" && scroll.direction !== "right")) return
      event.preventDefault()
      event.stopPropagation()
    }
  }
}

function prepareDiagram(
  kind: DiagramKind,
  source: string,
  options: MermaidMarkdownRendererOptions,
  layoutMaxWidth: number,
): PreparedDiagram {
  const colors = options.colors ?? {}
  const compact = options.compact ?? true
  switch (kind) {
    case "flowchart": {
      const grid = drawFlowchartDiagramGrid(parseMermaidFlowchartDiagram(source), {
        compact,
        layoutMaxWidth,
      })
      const size = grid.getTextSize({ trimTop: true, trimBottom: true })
      return {
        kind,
        source,
        text: renderGridStyledText(
          grid,
          resolveFlowchartStyleColors({
            node: color(colors.boxText ?? colors.primary),
            nodeBorder: color(colors.boxBorder ?? colors.muted),
            database: color(colors.boxText ?? colors.primary),
            databaseBorder: color(colors.boxBorder ?? colors.muted),
            edge: color(colors.line ?? colors.secondary),
            label: color(colors.text),
            group: color(colors.group ?? colors.muted),
            groupLabel: color(colors.groupText ?? colors.group ?? colors.muted),
          }),
          { label: color(colors.labelBackground) },
        ),
        height: size.height,
      }
    }
    case "gitGraph": {
      const grid = drawGitGraphDiagramGrid(parseMermaidGitGraphDiagram(source))
      const size = grid.getTextSize({ trimBottom: true })
      return {
        kind,
        source,
        text: renderGitGraphGridStyledText(
          grid,
          resolveGitGraphStyleColors({
            primary: color(colors.primary),
            secondary: color(colors.secondary),
            muted: color(colors.muted),
            warning: color(colors.warning),
            text: color(colors.text),
          }),
        ),
        height: size.height,
      }
    }
    case "gantt": {
      const grid = drawGanttDiagramGrid(parseMermaidGanttDiagram(source), { ...options.gantt, layoutMaxWidth })
      const size = grid.getTextSize({ trimBottom: true })
      return {
        kind,
        source,
        text: renderGanttGridStyledText(
          grid,
          resolveGanttStyleColors({
            title: color(colors.text),
            axis: color(colors.muted),
            background: color(colors.background),
            section: color(colors.secondary),
            task: color(colors.primary),
            active: color(colors.primary),
            critical: color(colors.warning),
            done: color(colors.muted),
          }),
        ),
        height: size.height,
      }
    }
    case "sequence": {
      const grid = drawSequenceDiagramGrid(parseMermaidSequenceDiagram(source), { compact })
      const size = grid.getTextSize()
      return {
        kind,
        source,
        text: renderSequenceGridStyledText(
          grid,
          resolveSequenceStyleColors({
            participant: color(colors.primary),
            lifeline: color(colors.muted),
            group: color(colors.secondary),
            request: color(colors.request ?? colors.primary),
            response: color(colors.response ?? colors.primary),
            fragment: color(colors.secondary),
            fragmentLabelBg: color(colors.background),
            note: color(colors.note ?? colors.warning),
            noteBg: color(colors.noteBackground ?? colors.background),
          }),
        ),
        height: size.height,
      }
    }
    case "state": {
      const grid = drawStateDiagramGrid(parseMermaidStateDiagram(source), { layoutMaxWidth })
      const size = grid.getTextSize({ trimTop: true, trimBottom: true })
      return {
        kind,
        source,
        text: renderStateGridStyledText(
          grid,
          resolveStateStyleColors({
            state: color(colors.boxText ?? colors.primary),
            stateBorder: color(colors.boxBorder ?? colors.primary),
            composite: color(colors.group ?? colors.muted),
            compositeLabel: color(colors.groupText ?? colors.group ?? colors.muted),
            transition: color(colors.line ?? colors.secondary),
            label: color(colors.text),
            noteBorder: color(colors.noteBorder ?? colors.warning),
            noteText: color(colors.noteText ?? colors.warning),
            noteConnector: color(colors.noteConnector ?? colors.muted),
            sta"#;

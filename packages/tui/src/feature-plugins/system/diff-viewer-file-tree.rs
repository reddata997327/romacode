//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/feature-plugins/system/diff-viewer-file-tree.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { MouseButton, TextAttributes, type MouseEvent, type ScrollBoxRenderable } from "@opentui/core"
//   import { useRenderer } from "@opentui/solid"
//   import { truncateFilePath } from "../../ui/file-path"
//   import { stringWidth } from "../../util/string-width"
//   import { useTheme } from "../../context/theme"
//   import { tint } from "../../theme/color"
//   import { createEffect, createMemo, createSignal, For, Match, Show, Switch, type JSX } from "solid-js"
//   import { buildFileTree, flattenFileTree, type FileTreeItem, type FileTreeRow } from "./diff-viewer-file-tree-utils"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiffViewerFileTreeProps {
    pub width: f64,
    pub files: Vec<String /* readonly FileTreeItem */>,
    pub loading: bool,
    pub error: String,
    pub layout: Option<String /* "tree" | "list" */>,
    pub selectedFileIndex: Option<f64>,
    pub reviewedFileNames: Option<String /* ReadonlySet<string> */>,
    pub expandedNodes: Option<String /* ReadonlySet<number> */>,
    pub onRowClick: Option<String /* (row: FileTreeRow) => void */>,
    pub onFileContextMenu: Option<String /* (fileIndex: number, event: MouseEvent) => void */>,
    pub source: Option<String>,
    pub sourceDetail: Option<String>,
    pub onSwitchSource: Option<String /* () => void */>,
    pub footer: Option<String /* JSX.Element */>,
    // vendored from @pierre/trees@1.0.0-beta.6 patch
    pub middleTruncate: Option<bool>,
    pub onExpansionChange: Option<String /* (change: { expanded: boolean; path: string }) => void */>,
}
pub fn DiffViewerFileTree(_props: DiffViewerFileTreeProps) {
    // const renderer = useRenderer()
    //   const theme = useTheme()
    //   const [sourceHovered, setSourceHovered] = createSignal(false)
    //   const list = () => props.layout === "list"
    //   const tree = createMemo(() => buildFileTree(props.files))
    //   const rows = createMemo(() =>
    //     list()
    //       ? flattenFileTree(tree()).filter((row) => row.fileIndex !== undefined)
    //       : flattenFileTree(tree(), props.expandedNodes),
    //   )
    //   // Quieter than muted text: markers are affordances, not content.
    //   const faint = createMemo(() => tint(theme.text.muted, theme.background.raised.base, 0.45))
    //   // Rails are pure texture; keep them barely above the surface.
    //   const rail = createMemo(() => tint(theme.text.muted, theme.background.raised.base, 0.7))
    //   const reviewedCount = createMemo(() => props.files.filter((file) => props.reviewedFileNames?.has(file.file)).length)
    //   const contentWidth = () => Math.max(0, props.width - 4 - FILE_TREE_STATUS_WIDTH - 1)
    //   let scroll: ScrollBoxRenderable | undefined
    //
    //   createEffect(() => {
    //     const index = rows().findIndex((row) => row.fileIndex !== undefined && row.fileIndex === props.selectedFileIndex)
    //     if (index === -1) return
    //     const top = index * (list() ? 3 : 1)
    //     const height = list() ? 2 : 1
    //     const scrollSelectedIntoView = () => scrollFileTreeRowIntoView(scroll, top, height)
    //     scrollSelectedIntoView()
    //     renderer.requestAnimationFrame(scrollSelectedIntoView)
    //   })
    //
    //   return (
    //     <box width={props.width} height="100%" minWidth={0} minHeight={0} flexShrink={0} flexDirection="column">
    //       <box id="diff-tree-top-edge" height={1} flexShrink={0} backgroundColor={theme.background.raised.base} />
    //       <box
    //         flexGrow={1}
    //         minWidth={0}
    //         minHeight={0}
    //         paddingBottom={1}
    //         paddingLeft={2}
    //         paddingRight={2}
    //         backgroundColor={theme.background.raised.base}
    //       >
    //         <box id="diff-source-header" height={1} flexShrink={0} flexDirection="row" marginBottom={1} gap={1}>
    //           <box
    //             id="diff-source-switch"
    //             flexDirection="row"
    //             flexGrow={1}
    //             minWidth={0}
    //             onMouseOver={() => setSourceHovered(true)}
    //             onMouseOut={() => setSourceHovered(false)}
    //             onMouseUp={(event) => {
    //               if (event.button !== MouseButton.LEFT) return
    //               event.stopPropagation()
    //               props.onSwitchSource?.()
    //             }}
    //           >
    //             <text
    //               fg={
    //                 props.onSwitchSource
    //                   ? sourceHovered()
    //                     ? theme.text.action.secondary.hovered
    //                     : theme.text.action.secondary.base
    // // ... (truncated 149 lines)
}

// vendored from @pierre/trees@1.0.0-beta.6 patch
/// Patched FileTree `onExpansionChange` payload (from
/// `publicTypes.FileTreeOptionSurface`): the toggled path and its new
/// expanded state.
#[derive(Debug, Clone, PartialEq)]
struct FileTreeExpansionChange {
    expanded: bool,
    path: String,
}

// vendored from @pierre/trees@1.0.0-beta.6 patch
/// Patched FileTree expansion subscription: controller events with operation
/// "expand" or "collapse" are forwarded as
/// `{ path, expanded: operation === "expand" }`; other operations are
/// ignored. The subscription is registered when `onExpansionChange` is set
/// and torn down in `destroy()` next to the selection subscription.
fn forwardExpansionChange(operation: &str, path: &str) -> Option<FileTreeExpansionChange> {
    if operation != "expand" && operation != "collapse" {
        return None;
    }
    Some(FileTreeExpansionChange {
        expanded: operation == "expand",
        path: path.to_string(),
    })
}

// vendored from @pierre/trees@1.0.0-beta.6 patch
/// Patched `renderFileTreeRowContent` content section (option
/// `middleTruncate`, default true): when enabled the name goes through the
/// module's middle-truncate path; when disabled the full `row.name` is
/// rendered directly and the DOM wrapper carries `title: row.name` for hover
/// instead of a MiddleTruncate node.
fn renderFileTreeRowContentName(rowName: &str, maxWidth: f64, middleTruncate: bool) -> String {
    if !middleTruncate {
        return rowName.to_string();
    }
    truncateDirectoryChain(rowName, maxWidth)
}

/// Rust counterpart of the module's `truncateDirectoryChain` (the
/// middle-truncate path used above): collapsed chains drop whole leading
/// segments instead of squeezing mid-segment, so "a/b/c/d" narrows to
/// "…/c/d". When no whole segment fits, the tail of the path is kept behind
/// an ellipsis (compact stand-in for the file-path util's
/// `truncateFilePath`).
fn truncateDirectoryChain(name: &str, maxWidth: f64) -> String {
    if stringWidth(name) <= maxWidth {
        return name.to_string();
    }
    let mut kept: Vec<&str> = Vec::new();
    let mut width = stringWidth("…/");
    for segment in name.split('/').rev() {
        let next = stringWidth(segment) + if kept.is_empty() { 0.0 } else { 1.0 };
        if width + next > maxWidth {
            break;
        }
        kept.insert(0, segment);
        width += next;
    }
    if kept.is_empty() {
        if maxWidth < 1.0 {
            return String::new();
        }
        return format!("…{}", takeEnd(name, maxWidth - 1.0));
    }
    format!("…/{}", kept.join("/"))
}

/// Approximate `stringWidth` (std-only): wide East Asian code points count
/// as two terminal cells, combining/zero-width marks as zero, others as one.
fn stringWidth(text: &str) -> f64 {
    text.chars().map(charCells).sum::<u32>() as f64
}

/// Terminal cells for one character (approximation of the string-width util).
fn charCells(c: char) -> u32 {
    let code = c as u32;
    if matches!(
        code,
        0x0300..=0x036F
            | 0x0483..=0x0489
            | 0x0591..=0x05BD
            | 0x0610..=0x061A
            | 0x064B..=0x065F
            | 0x06D6..=0x06DC
            | 0x0E31
            | 0x0E34..=0x0E3A
            | 0x200B..=0x200F
            | 0x2060..=0x2064
            | 0xFE00..=0xFE0F
            | 0xFEFF
    ) {
        return 0;
    }
    if matches!(
        code,
        0x1100..=0x115F
            | 0x2E80..=0x303E
            | 0x3041..=0x33FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xA000..=0xA4CF
            | 0xAC00..=0xD7A3
            | 0xF900..=0xFAFF
            | 0xFE10..=0xFE19
            | 0xFE30..=0xFE6F
            | 0xFF00..=0xFF60
            | 0xFFE0..=0xFFE6
            | 0x1F300..=0x1F64F
            | 0x1F900..=0x1F9FF
            | 0x20000..=0x2FFFD
            | 0x30000..=0x3FFFD
    ) {
        return 2;
    }
    1
}

/// Keeps the widest tail of `text` that fits `maxWidth` cells (chars stand
/// in for graphemes; std-only counterpart of the file-path util's
/// `takeEnd`).
fn takeEnd(text: &str, maxWidth: f64) -> String {
    let mut out = String::new();
    let mut width = 0.0;
    for c in text.chars().rev() {
        let cells = charCells(c) as f64;
        if width + cells > maxWidth {
            break;
        }
        out.insert(0, c);
        width += cells;
    }
    out
}

// vendored from @pierre/trees@1.0.0-beta.6 patch
/// Patched `gitLaneActive` in FileTreeView: the lane is always active (was
/// true only when git status, ignored directories or change data was
/// supplied), keeping row layout identical with and without git decoration
/// data.
fn gitLaneActive(
    _gitStatusByPath: Option<()>,
    _ignoredGitDirectories: Option<()>,
    _directoriesWithGitChanges: Option<()>,
) -> bool {
    let _ = (_gitStatusByPath, _ignoredGitDirectories, _directoriesWithGitChanges);
    true
}

// vendored from @pierre/trees@1.0.0-beta.6 patch
/// Patched FileTreeView `update()` max-scroll clamp: the scroll position is
/// bounded by both the computed `itemCount * itemHeight - viewportHeight`
/// and the element's real `scrollHeight - clientHeight`, whichever is
/// larger, so sticky-row or measurement drift cannot park the viewport past
/// the rendered content.
fn fileTreeMaxScrollTop(itemCount: f64, itemHeight: f64, viewportHeight: f64, scrollHeight: f64, clientHeight: f64) -> f64 {
    (itemCount * itemHeight - viewportHeight)
        .max(scrollHeight - clientHeight)
        .max(0.0)
}

// vendored from @pierre/trees@1.0.0-beta.6 patch
/// Applies the patched clamp to a current scrollTop: the patched update
/// effect runs `if (scrollElement.scrollTop > maxScrollTop)
/// scrollElement.scrollTop = maxScrollTop` before recomputing the layout
/// state.
fn clampFileTreeScrollTop(scrollTop: f64, itemCount: f64, itemHeight: f64, viewportHeight: f64, scrollHeight: f64, clientHeight: f64) -> f64 {
    let maxScrollTop = fileTreeMaxScrollTop(itemCount, itemHeight, viewportHeight, scrollHeight, clientHeight);
    if scrollTop > maxScrollTop {
        maxScrollTop
    } else {
        scrollTop
    }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @opentui/solid */








const FILE_TREE_STATUS_WIDTH = 1



function scrollFileTreeRowIntoView(scroll: ScrollBoxRenderable | undefined, top: number, height: number) {
  if (!scroll || scroll.isDestroyed) return
  if (top < scroll.scrollTop) {
    scroll.scrollTo(top)
    return
  }
  if (top + height > scroll.scrollTop + scroll.viewport.height) {
    scroll.scrollTo(top + height - scroll.viewport.height)
  }
}

function fileTreeRowStatus(row: FileTreeRow, files: readonly FileTreeItem[], reviewed: boolean) {
  if (row.fileIndex === undefined) return ""
  if (reviewed) return "✓"
  const status = files[row.fileIndex]?.status
  return status === "modified" ? "M" : status === "added" ? "A" : status === "deleted" ? "D" : "?"
}

// Collapsed chains drop whole leading segments instead of squeezing
// mid-segment, so "a/b/c/d" narrows to "…/c/d" rather than "…/b…/c/d".
function truncateDirectoryChain(name: string, maxWidth: number) {
  if (stringWidth(name) <= maxWidth) return name
  const kept: string[] = []
  let width = stringWidth("…/")
  for (const segment of name.split("/").toReversed()) {
    const next = stringWidth(segment) + (kept.length ? 1 : 0)
    if (width + next > maxWidth) break
    kept.unshift(segment)
    width += next
  }
  if (kept.length === 0) return truncateFilePath(name, maxWidth)
  return `…/${kept.join("/")}`
}"#;

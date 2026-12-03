//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/feature-plugins/system/diff-viewer-file-tree-utils.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileTreeItem {
    pub file: String,
    pub status: Option<String /* "added" | "deleted" | "modified" */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileTreeNode {
    pub id: f64,
    pub name: String,
    pub parent: f64,
    pub children: Vec<f64>,
    pub depth: f64,
    pub kind: String /* "directory" | "file" */,
    pub fileIndex: Option<f64>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileTree {
    pub roots: Vec<f64>,
    pub nodes: Vec<FileTreeNode>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileTreeRow {
    pub id: f64,
    pub depth: f64,
    pub kind: String /* "directory" | "file" */,
    pub name: String,
    pub fileIndex: Option<f64>,
}
// Original TypeScript signature (returns FileTree).
pub fn buildFileTree(_files: Vec<String /* readonly FileTreeItem */>) {
    // const roots: number[] = []
    //   const nodes: FileTreeNode[] = []
    //   const directoryByPath = new Map<string, number>()
    //
    //   files.forEach((file, fileIndex) => {
    //     const segments = file.file.split("/").filter(Boolean)
    //     if (segments.length === 0) return
    //
    //     const parent = segments.slice(0, -1).reduce(
    //       (state, segment) => {
    //         const directoryPath = state.path ? `${state.path}/${segment}` : segment
    //         const existing = directoryByPath.get(directoryPath)
    //         if (existing !== undefined) return { id: existing, path: directoryPath, depth: state.depth + 1 }
    //
    //         const id = addFileTreeNode(nodes, roots, {
    //           name: segment,
    //           parent: state.id,
    //           depth: state.depth,
    //           kind: "directory",
    //         })
    //         directoryByPath.set(directoryPath, id)
    //         return { id, path: directoryPath, depth: state.depth + 1 }
    //       },
    //       { id: undefined as number | undefined, path: "", depth: 0 },
    //     )
    //
    //     addFileTreeNode(nodes, roots, {
    //       name: segments[segments.length - 1]!,
    //       parent: parent.id,
    //       depth: parent.depth,
    //       kind: "file",
    //       fileIndex,
    //     })
    //   })
    //
    //   const tree = { roots, nodes }
    //   tree.roots.sort((left, right) => compareFileTreeNodes(tree, left, right))
    //   tree.nodes.forEach((node) => node.children.sort((left, right) => compareFileTreeNodes(tree, left, right)))
    //   return tree
}
// Original TypeScript signature (returns FileTreeRow[]).
pub fn flattenFileTree(_tree: FileTree, _expanded: String /* ReadonlySet<number> */) {
    // const rows: FileTreeRow[] = []
    //   const visit = (id: number, depth: number) => {
    //     const node = tree.nodes[id]!
    //     if (node.kind === "file") {
    //       rows.push({
    //         id: node.id,
    //         depth,
    //         kind: node.kind,
    //         name: node.name,
    //         fileIndex: node.fileIndex,
    //       })
    //       return
    //     }
    //
    //     const chain = collapsedFileTreeDirectoryChain(tree, node.id)
    //     const last = chain[chain.length - 1]!
    //     rows.push({
    //       id: node.id,
    //       depth,
    //       kind: node.kind,
    //       name: chain.map((item) => item.name).join("/"),
    //       fileIndex: node.fileIndex,
    //     })
    //     if (!expanded || expanded.has(node.id)) last.children.forEach((child) => visit(child, depth + 1))
    //   }
    //   tree.roots.forEach((root) => visit(root, 0))
    //   return rows
}
pub fn compareFileTreeNodes(_tree: FileTree, _left: f64, _right: f64) {
    // const leftNode = tree.nodes[left]!
    //   const rightNode = tree.nodes[right]!
    //   if (leftNode.kind !== rightNode.kind) return leftNode.kind === "directory" ? -1 : 1
    //   if (leftNode.name < rightNode.name) return -1
    //   if (leftNode.name > rightNode.name) return 1
    //   return left - right
}
pub fn fileTreeFileSelection(_tree: FileTree, _fileIndex: f64) {
    // const node = tree.nodes.find((item) => item.kind === "file" && item.fileIndex === fileIndex)
    //   if (!node) return undefined
    //   return {
    //     expandedNodes: fileTreeParentDirectories(tree, node.id),
    //   }
}
pub fn singlePatchFileIndex(_selected: f64, _current: f64, _first: f64) {
    // return selected ?? current ?? first
}
pub fn orderedPatchFileIndexes(_rows: Vec<String /* readonly FileTreeRow */>) {
    // return rows.flatMap((row) => (row.fileIndex === undefined ? [] : [row.fileIndex]))
}
pub fn showDiffViewerFileTree(_showFileTree: bool, _fileCount: f64) {
    // return showFileTree && fileCount > 0
}
pub fn movePatchFileIndex(_fileIndexes: Vec<String /* readonly number */>, _current: f64, _offset: f64) {
    // if (fileIndexes.length === 0) return undefined
    //   const index = current === undefined ? -1 : fileIndexes.indexOf(current)
    //   if (index === -1) return fileIndexes[0]
    //   return fileIndexes[Math.max(0, Math.min(fileIndexes.length - 1, index + offset))]
}
pub fn allExpandedFileTreeDirectories(_tree: FileTree) {
    // return new Set(tree.nodes.filter((node) => node.kind === "directory").map((node) => node.id))
}
pub fn toggleFileTreeDirectory(_tree: FileTree, _expanded: String /* ReadonlySet<number> */, _selected: f64) {
    // if (selected === undefined || tree.nodes[selected]?.kind !== "directory") return expanded
    //   const next = new Set(expanded)
    //   if (next.has(selected)) next.delete(selected)
    //   else next.add(selected)
    //   return next
}

// vendored from @pierre/trees@1.0.0-beta.6 patch
/// Patched controller listener event (`internalTypes.FileTreeControllerListener`):
/// subscribers receive the tree event that triggered the update - the
/// operation ("expand" | "collapse") and the toggled path - instead of a
/// bare notification.
#[derive(Debug, Clone, PartialEq)]
struct FileTreeControllerEvent {
    /// "expand" | "collapse"
    operation: &'static str,
    path: String,
}

// vendored from @pierre/trees@1.0.0-beta.6 patch
/// Patched `FileTreeController.#emit(event)`: every listener is invoked with
/// the triggering event (None for non-mutating refreshes), so consumers such
/// as the FileTree expansion subscription can react to expand/collapse
/// without polling controller state.
fn emitFileTreeControllerEvent(
    listeners: &[Box<dyn Fn(Option<&FileTreeControllerEvent>)>],
    event: Option<&FileTreeControllerEvent>,
) {
    for listener in listeners {
        listener(event);
    }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function collapsedFileTreeDirectoryChain(tree: FileTree, id: number): FileTreeNode[] {
  const node = tree.nodes[id]!
  const child = node.children.length === 1 ? tree.nodes[node.children[0]!] : undefined
  if (child?.kind !== "directory") return [node]
  return [node, ...collapsedFileTreeDirectoryChain(tree, child.id)]
}

















function addFileTreeNode(nodes: FileTreeNode[], roots: number[], input: Omit<FileTreeNode, "id" | "children">) {
  const id = nodes.length
  nodes.push({ ...input, id, children: [] })
  if (input.parent === undefined) roots.push(id)
  else nodes[input.parent]!.children.push(id)
  return id
}

function fileTreeParentDirectories(tree: FileTree, id: number) {
  const result = new Set<number>()
  for (let parent = tree.nodes[id]?.parent; parent !== undefined; parent = tree.nodes[parent]?.parent) {
    result.add(parent)
  }
  return result
}"#;

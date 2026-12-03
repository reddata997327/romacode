//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/routes/session/grouping/tree.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type GroupNode = String /* | { readonly type: "entry" */; // original: type GroupNode = | { readonly type: "entry"
// Original TypeScript signature (returns readonly GroupNode<Entry, Kind>[]).
pub fn groupEntries(_entries: Vec<String /* readonly Entry */>, _path: Vec<String /* (entry: Entry) => readonly Kind */>) {
    // const result: BuildingNode<Entry, Kind>[] = []
    //   entries.forEach((entry) => {
    //     appendEntry(result, entry, path(entry))
    //   })
    //   return result
}
// Original TypeScript signature (returns readonly GroupNode<Entry, Kind>[]).
pub fn mergeGroups(_left: String /* readonly GroupNode<Entry */, _Kind___: String, _right: String /* readonly GroupNode<Entry */, _Kind___: String) {
    // if (!left.length) return right
    //   if (!right.length) return left
    //   const a = left[left.length - 1]
    //   const b = right[0]
    //   if (a.type !== "group" || b.type !== "group" || a.kind !== b.kind) return [...left, ...right]
    //   return [
    //     ...left.slice(0, -1),
    //     {
    //       type: "group",
    //       kind: a.kind,
    //       size: a.size + b.size,
    //       children: mergeGroups(a.children, b.children),
    //     },
    //     ...right.slice(1),
    //   ]
}
// Original TypeScript signature (returns readonly [readonly GroupNode<Entry, Kind>[], readonly GroupNode<Entry, Kind>[]]).
pub fn splitGroups(_nodes: String /* readonly GroupNode<Entry */, _Kind___: String, _count: f64) {
    // if (!Number.isInteger(count) || count < 0) throw new RangeError("Group split requires a non-negative integer")
    //   if (count === 0) return [[], nodes]
    //   let offset = 0
    //   for (const [index, node] of nodes.entries()) {
    //     const end = offset + node.size
    //     if (count === end) return [nodes.slice(0, index + 1), nodes.slice(index + 1)]
    //     if (count < end) {
    //       if (node.type !== "group") throw new RangeError("Cannot split inside an entry")
    //       const size = count - offset
    //       const [left, right] = splitGroups(node.children, size)
    //       return [
    //         [...nodes.slice(0, index), { ...node, children: left, size }],
    //         [{ ...node, children: right, size: node.size - size }, ...nodes.slice(index + 1)],
    //       ]
    //     }
    //     offset = end
    //   }
    //   throw new RangeError("Group split exceeds entry count")
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"readonly entry: Entry; readonly size: 1 }
  | {
      readonly type: "group"
      readonly kind: Kind
      readonly children: readonly GroupNode<Entry, Kind>[]
      /** Number of descendant leaves, independent of disclosure state. */
      readonly size: number
    }

/**
 * Group adjacent entries by their configured nesting paths. For example, a read
 * can use ["exploration"] today or ["activity", "exploration"] in Low.
 * Entries are opaque: message/part identity, visibility and live state remain
 * owned by the session projection. A path of [] creates a standalone leaf.
 */


// Only freshly constructed nodes are writable; the published tree is readonly.
type BuildingNode<Entry, Kind extends string> =
  | { type: "entry"; entry: Entry; size: 1 }
  | { type: "group"; kind: Kind; children: BuildingNode<Entry, Kind>[]; size: number }

function appendEntry<Entry, Kind extends string>(
  nodes: BuildingNode<Entry, Kind>[],
  entry: Entry,
  path: readonly Kind[],
  depth = 0,
) {
  const kind = path[depth]
  if (kind === undefined) {
    nodes.push({ type: "entry", entry, size: 1 })
    return
  }
  const previous = nodes.at(-1)
  if (previous?.type === "group" && previous.kind === kind) {
    previous.size++
    appendEntry(previous.children, entry, path, depth + 1)
    return
  }
  const children: BuildingNode<Entry, Kind>[] = []
  appendEntry(children, entry, path, depth + 1)
  nodes.push({ type: "group", kind, children, size: 1 })
}

/**
 * Concatenate ordered, disjoint chunks, recursively merging compatible groups
 * at their seam. Untouched subtrees retain their object identity.
 *
 * This is concatenation, not ingestion: callers must reconcile overlapping
 * pages/replayed message IDs before merging. Equal payloads may be distinct
 * entries and must not be silently deduplicated here.
 */


/**
 * Split at a depth-first leaf offset. Group headers count as zero. Cached sizes
 * skip whole subtrees; only the ancestors crossing the cut are reconstructed.
 * The returned halves can be seam-merged again without changing their meaning.
 */"#;

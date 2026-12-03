//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/routes/session/anchors.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Renderable } from "@opentui/core"
//   import type { PartRef, SessionEntry, SessionNode } from "./grouping/session"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type AnchorTarget = String /* { type: "part" */; // original: type AnchorTarget = { type: "part"
pub fn anchorKey(_target: AnchorTarget) {
    // return target.type === "part"
    //     ? JSON.stringify(["part", target.ref.messageID, target.ref.partID])
    //     : JSON.stringify(["group", target.groupID])
}
// Original TypeScript signature (returns PartRef | undefined).
pub fn entryRef(_entry: SessionEntry) {
    // // Saved identities must not follow an in-place Solid store reconciliation.
    //   if (entry.type === "part") return { messageID: entry.ref.messageID, partID: entry.ref.partID }
    //   if (entry.type === "message") return { messageID: entry.messageID, partID: "message" }
}
pub fn groupID(_node: String /* Extract<SessionNode */, ___type___group____: String, _level: f64) {
    // const ref = firstRef(node.children)
    //   return ref && JSON.stringify([ref.messageID, ref.partID, node.kind, level])
}
// Original TypeScript signature (returns boolean).
pub fn containsAnchor(_node: String /* SessionEntry | Extract<SessionNode */, ___type___group____: String, _target: AnchorTarget, _level___0: String) {
    // if (node.type === "group") {
    //     if (target.type === "group" && groupID(node, level) === target.groupID) return true
    //     return node.children.some((child) =>
    //       containsAnchor(child.type === "entry" ? child.entry : child, target, level + 1),
    //     )
    //   }
    //   const ref = entryRef(node)
    //   return target.type === "part" && ref?.messageID === target.ref.messageID && ref.partID === target.ref.partID
}
pub fn createTimelineAnchors() {
    // const entries = new Map<string, Anchor>()
    //   const list = () =>
    //     [...entries.values()]
    //       .filter((anchor) => !anchor.node.isDestroyed && anchor.node.height > 0)
    //       .sort((a, b) => a.node.y - b.node.y)
    //   return {
    //     register(anchor: Anchor) {
    //       const key = anchorKey(anchor.target)
    //       entries.set(key, anchor)
    //       return () => {
    //         if (entries.get(key) === anchor) entries.delete(key)
    //       }
    //     },
    //     get(target: AnchorTarget) {
    //       const anchor = entries.get(anchorKey(target))
    //       return anchor && !anchor.node.isDestroyed && anchor.node.height > 0 ? anchor : undefined
    //     },
    //     forMessage(messageID: string) {
    //       return list().find((anchor) => anchor.target.type === "part" && anchor.target.ref.messageID === messageID)
    //     },
    //     messagePositions() {
    //       const seen = new Set<string>()
    //       return list().flatMap((anchor) => {
    //         if (anchor.target.type !== "part" || seen.has(anchor.target.ref.messageID)) return []
    //         const id = anchor.target.ref.messageID
    //         seen.add(id)
    //         return [{ id, y: anchor.node.y }]
    //       })
    //     },
    //     list,
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"ref: PartRef } | { type: "group"; groupID: string }

type Anchor = {
  target: AnchorTarget
  node: Pick<Renderable, "y" | "height" | "isDestroyed">
}



/** Whole non-assistant messages have one canonical UI body part. Derived
 * footer/usage rows use the preceding entry as their scroll reference. */




function firstRef(nodes: readonly SessionNode[]): PartRef | undefined {
  for (const node of nodes) {
    const ref = node.type === "entry" ? entryRef(node.entry) : firstRef(node.children)
    if (ref) return ref
  }
}



/** Only mounted parts and actual group headers register. Geometry stays in OpenTUI. */"#;

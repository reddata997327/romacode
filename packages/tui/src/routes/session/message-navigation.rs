//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/routes/session/message-navigation.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { SessionMessageInfo } from "@romacode/client"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn messageNavigationSlack(_input______top__number___viewportHeight__number___scrollHeight__number___currentSlack__number__: String) {
    // const contentHeight = input.scrollHeight - input.currentSlack
    //   return Math.max(0, Math.ceil(input.top + input.viewportHeight - contentHeight))
}
pub fn findMessageBoundary(_input______direction___next_____prev____children__readonly_MessageChild_____messages__readonly_SessionMessageInfo_____scrollTop__number___viewportY__number___currentID___string___userOnly___boolean__: String) {
    // const messages = new Map(input.messages.map((message) => [message.id, message]))
    //   const visible = input.children
    //     .flatMap((child) => {
    //       if (!child.id) return []
    //       const message = messages.get(child.id)
    //       if (!message) return []
    //       if (message.type === "user" && message.text.trim()) {
    //         const y = input.scrollTop + child.y - input.viewportY
    //         return [{ id: child.id, y, top: y }]
    //       }
    //       if (input.userOnly || message.type !== "assistant") return []
    //       if (!message.content.some((content) => content.type === "text" && content.text.trim())) return []
    //       const y = input.scrollTop + child.y - input.viewportY
    //       return [{ id: child.id, y, top: Math.max(0, y - 1) }]
    //     })
    //     .sort((a, b) => a.y - b.y)
    //
    //   const current = visible.findIndex((child) => child.id === input.currentID)
    //   if (current !== -1) return visible[current + (input.direction === "next" ? 1 : -1)] ?? null
    //   if (input.direction === "next") return visible.find((child) => child.y > input.scrollTop) ?? null
    //   return visible.findLast((child) => child.y < input.scrollTop) ?? null
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type MessageChild = {
  readonly id?: string
  readonly y: number
}"#;

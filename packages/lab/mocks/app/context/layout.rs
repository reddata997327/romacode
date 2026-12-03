//! Rust counterpart of the TypeScript module `romacode/packages/lab/mocks/app/context/layout.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { useLocation } from "../../solid-router"
//   import { createSignal, type ParentProps } from "solid-js"
//   import type { ServerConnection } from "@/runtime/server/registry"
//   import type { Project } from "@/runtime/server/types"
//   import { requireServerKey } from "@/shell/routes/session"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type LocalProject = String /* Partial<Project> & { worktree: string */; // original: type LocalProject = Partial<Project> & { worktree: string
pub type LayoutRoute = String /* | { type: "home" }
  | { type: "settings" }
  | { type: "connect" }
  | { type: "components" }
  | { type: "draft" */; // original: type LayoutRoute = | { type: "home" }
  | { type: "settings" }
  | { type: "connect" }
  | { type: "components" }
  | { type: "draft"
// Original TypeScript signature (returns LayoutRoute).
pub fn currentRoute(_pathname: String, _search: String) {
    // const parts = pathname.split("/").filter(Boolean)
    //
    //   if (parts.length === 0) return { type: "home" }
    //
    //   if (parts[0] === "settings") return { type: "settings" }
    //
    //   if (parts[0] === "connect") return { type: "connect" }
    //
    //   if (parts[0] === "components") return { type: "components" }
    //
    //   if (parts[0] === "new-session") {
    //     const draftID = new URLSearchParams(search).get("draftId")
    //
    //     return draftID ? { type: "draft", draftID } : { type: "home" }
    //   }
    //
    //   if (parts[0] === "server" && parts[2] === "session" && parts[3]) {
    //     return { type: "session", server: requireServerKey(parts[1]), sessionId: parts[3] }
    //   }
    //
    //   return { type: "home" }
}
pub fn getProjectAvatarVariant(_key: String) {
    // if (key === "mint") return "cyan" as const
    //
    //   if (key === "lime") return "green" as const
    //
    //   if (
    //     key === "orange" ||
    //     key === "yellow" ||
    //     key === "cyan" ||
    //     key === "green" ||
    //     key === "red" ||
    //     key === "pink" ||
    //     key === "blue" ||
    //     key === "purple" ||
    //     key === "gray"
    //   )
    //     return key
    //
    //   return "gray" as const
}
pub fn useCurrentRoute() {
    // const location = useLocation()
    //
    //   return () => currentRoute(location.pathname, location.search)
}
pub fn LayoutProvider(_props: ParentProps) {
    // return props.children
}
pub fn useLayout() {
    // const route = useCurrentRoute()
    //
    //   return {
    //     route,
    //     home: {
    //       selection: () => ({ server: undefined as string | undefined, directory: undefined as string | undefined }),
    //     },
    //     tabs: () => tabs,
    //     view: () => view,
    //     fileTree: {
    //       setTab() {},
    //     },
    //     handoff: {
    //       setTabs() {},
    //     },
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"expanded?: boolean }

 draftID: string }
  | { type: "session"; sessionId: string; server: ServerConnection.Key }





const [all, setAll] = createSignal<string[]>([])

const [active, setActive] = createSignal<string | undefined>(undefined)

const [sideOpen, setSideOpen] = createSignal(false)



const tabs = {
  all,
  active,
  open(tab: string) {
    setAll((current) => (current.includes(tab) ? current : [...current, tab]))
  },
  setActive(tab: string) {
    if (!all().includes(tab)) {
      tabs.open(tab)
    }

    setActive(tab)
  },
}

const view = {
  side: {
    opened: sideOpen,
    toggle() {
      setSideOpen((opened) => !opened)
    },
  },
}"#;

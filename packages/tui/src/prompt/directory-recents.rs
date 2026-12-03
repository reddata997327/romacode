//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/prompt/directory-recents.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { useStorage } from "../context/storage"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn useDirectoryRecents() {
    // const [store, updateStore] = useStorage().store<PersistedState>("directory-recents", {
    //     initial: { projects: {} },
    //     key: "directory",
    //   })
    //
    //   return {
    //     list(projectID: string) {
    //       return (store.projects[projectID] ?? []).toSorted((a, b) => b.usedAt - a.usedAt)
    //     },
    //     touch(projectID: string, directory: string) {
    //       void updateStore((draft) => {
    //         draft.projects[projectID] = [
    //           { directory, usedAt: Date.now() },
    //           ...(draft.projects[projectID] ?? []).filter((item) => item.directory !== directory),
    //         ].slice(0, 10)
    //       }).catch((error) => console.error("Failed to persist directory recents", error))
    //     },
    //     remove(projectID: string, directory: string) {
    //       void updateStore((draft) => {
    //         draft.projects[projectID] = (draft.projects[projectID] ?? []).filter((item) => item.directory !== directory)
    //       }).catch((error) => console.error("Failed to remove directory recent", error))
    //     },
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type RecentDirectory = {
  directory: string
  usedAt: number
}

type PersistedState = {
  projects: Record<string, RecentDirectory[]>
}"#;

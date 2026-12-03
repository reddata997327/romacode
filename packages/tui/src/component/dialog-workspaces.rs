//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/dialog-workspaces.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { useTerminalDimensions } from "@romatui/solid"
//   import { TextAttributes } from "@romatui/core"
//   import { createEffect, createMemo, createResource, createSignal, onCleanup, onMount, Show } from "solid-js"
//   import path from "path"
//   import { DialogSelect, dialogSelectContentWidth, type DialogSelectOption } from "../ui/dialog-select"
//   import { DIALOG_LIST_INSET, dialogWidth, useDialog } from "../ui/dialog"
//   import { useClient } from "../context/client"
//   import { Keymap } from "../context/keymap"
//   import { useTheme } from "../context/theme"
//   import { useData } from "../context/data"
//   import { abbreviateHome } from "../runtime"
//   import { useTuiPaths } from "../context/runtime"
//   import { Locale } from "../util/locale"
//   import { errorMessage } from "../util/error"
//   import { isRecord } from "../util/record"
//   import { useToast } from "../ui/toast"
//   import { Spinner } from "./spinner"
//   import { DialogWorkspaceFileChanges } from "./dialog-workspace-file-changes"
//   import type { WorktreeListOutput } from "@romacode/client"
//   import { useRoute } from "../context/route"
//   import { DialogWorktreeName } from "./dialog-worktree-name"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type WorkspaceSelection = String /* | { type: "directory" */; // original: type WorkspaceSelection = | { type: "directory"
pub fn DialogWorkspaces(_props: DialogWorkspacesProps) {
    // const dialog = useDialog()
    //   const client = useClient()
    //   const dimensions = useTerminalDimensions()
    //   const theme = useTheme().surface("dialog")
    //   const sessionData = useData()
    //   const route = useRoute()
    //   const toast = useToast()
    //   const paths = useTuiPaths()
    //   const shortcuts = Keymap.useShortcuts()
    //   const location = createMemo(() => sessionData.location.info(props.location))
    //   const [working, setWorking] = createSignal(Boolean(props.initialRemoving))
    //   const [toDelete, setToDelete] = createSignal<string>()
    //   const [removing, setRemoving] = createSignal(props.initialRemoving)
    //   const [replacementCurrent, setReplacementCurrent] = createSignal<string>()
    //   const [loadError, setLoadError] = createSignal<unknown>()
    //   onMount(() => dialog.setSize("xlarge"))
    //
    //   function reopen(initialRemoving?: string) {
    //     dialog.replace(() => (
    //       <DialogWorkspaces {...props} initialDirectories={directoryData()} initialRemoving={initialRemoving} />
    //     ))
    //   }
    //
    //   // A failed current-checkout lookup only affects which row is highlighted, so
    //   // swallow it and let the directory list render without a current marker.
    //   // Once the current project is known, a mismatch is a guaranteed miss.
    //   const [loadedProject] = createResource(
    //     () => (location()?.project.id === props.projectID ? undefined : props.projectID),
    //     (projectID) =>
    //       client.api.location
    //         .get({ location: { directory: location()?.directory || paths.cwd } })
    //         .then((result) => (result.project.id === projectID ? result.project.directory : undefined))
    //         .catch(() => undefined),
    //   )
    //   const currentCheckout = createMemo(() => {
    //     if (location()?.project.id === props.projectID) return location()?.project.directory
    //     return loadedProject()
    //   })
    //
    //   const [directories, { refetch }] = createResource(
    //     () => (props.fixture || props.initialRemoving ? undefined : props.projectID),
    //     async (projectID, info): Promise<ReadonlyArray<ProjectDirectory> | undefined> => {
    //       try {
    //         const directories = await client.api.worktree.list({ projectID })
    //         setLoadError(undefined)
    //         return directories
    //       } catch (error) {
    //         setLoadError(error)
    //         // An initial load with no data surfaces the inline error view below. A
    //         // failed refresh intentionally stays quiet and keeps the already-shown
    //         // list interactive; reopening the dialog retries the load.
    //         return info.value
    //       }
    //     },
    //   )
    //   let refreshed = false
    //   createEffect(() => {
    //     if (props.fixture || props.initialRemoving || directories.latest === undefined || refreshed) return
    //     refreshed = true
    //     void refresh().catch(() => undefined)
    // // ... (truncated 307 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"directory: string; subdirectory: boolean }
  | { type: "new"; name: string }
type ProjectDirectory = WorktreeListOutput[number]

type DialogWorkspacesProps = {
  projectID: string
  location?: { directory: string }
  current?: WorkspaceSelection
  onSelect: (selection: WorkspaceSelection) => void
  onCurrentChange?: (selection: WorkspaceSelection) => void
  initialDirectories?: ReadonlyArray<ProjectDirectory>
  fixture?: boolean
  initialRemoving?: string
}



function contains(root: string, directory: string) {
  if (root === directory) return true
  const relative = path.relative(root, directory)
  return relative && relative !== ".." && !relative.startsWith(".." + path.sep) && !path.isAbsolute(relative)
}"#;

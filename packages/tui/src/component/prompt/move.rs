//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/prompt/move.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createEffect, createMemo, createSignal, onCleanup } from "solid-js"
//   import { useTuiPaths } from "../../context/runtime"
//   import { errorMessage } from "../../util/error"
//   import { useDialog } from "../../ui/dialog"
//   import { useClient } from "../../context/client"
//   import { useToast } from "../../ui/toast"
//   import { DialogWorkspaces, type WorkspaceSelection } from "../dialog-workspaces"
//   import { useData } from "../../context/data"
//   import { useLocation } from "../../context/location"
//   import { useRoute } from "../../context/route"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn usePromptMove(_input: String /* { projectID: () => string | undefined; sessionID: () => string | undefined } */) {
    // const dialog = useDialog()
    //   const client = useClient()
    //   const toast = useToast()
    //   const data = useData()
    //   const currentLocation = useLocation()
    //   const route = useRoute()
    //   const paths = useTuiPaths()
    //   const [creating, setCreating] = createSignal(false)
    //   const [creatingDots, setCreatingDots] = createSignal(3)
    //   const [progress, setProgress] = createSignal<string>()
    //   const [destination, setDestination] = createSignal<WorkspaceSelection>()
    //
    //   function homeLocation() {
    //     const location = currentLocation.ref ?? data.location.default()
    //     return { ...location, directory: location.directory || paths.cwd }
    //   }
    //
    //   async function create(name: string) {
    //     setCreating(true)
    //     setProgress("Creating worktree")
    //     try {
    //       const sessionID = input.sessionID()
    //       const session = sessionID ? await resolveSession(sessionID) : undefined
    //       if (sessionID && !session) throw new Error("Unable to determine current session location")
    //       const location = session?.location ?? homeLocation()
    //       if (!data.location.info(location)) await data.location.syncInfo(location)
    //       const project = data.location.info(location)?.project
    //       if (!project) throw new Error("Unable to determine current project")
    //       const result = await client.api.worktree.create({
    //         projectID: project.id,
    //         name,
    //       })
    //       const directory = result.directory
    //       if (!directory) throw new Error("No worktree directory returned")
    //
    //       // Seed the location store before optimistic session creation mounts the
    //       // destination. A raw read initializes the server location but leaves the
    //       // optimistic session without its project until the create request echoes.
    //       await data.location.syncInfo({ directory })
    //
    //       setProgress("Creating session")
    //       return directory
    //     } catch (err) {
    //       setDestination(undefined)
    //       setProgress(undefined)
    //       setCreating(false)
    //       toast.show({ title: "Creating workspace failed", message: errorMessage(err), variant: "error" })
    //       return
    //     }
    //   }
    //
    //   async function open() {
    //     const projectID = await resolveProjectID()
    //     if (!projectID) {
    //       toast.show({ message: "Unable to determine current project", variant: "error" })
    //       return
    //     }
    //     const sessionID = input.sessionID()
    //     const session = sessionID ? await resolveSession(sessionID) : undefined
    //     dialog.replace(() => (
    // // ... (truncated 108 lines)
}

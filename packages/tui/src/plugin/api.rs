//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/plugin/api.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { PluginContextProvider } from "@romacode/plugin/tui"
//   import {
//   import type {
//   import type { Placement, PlacementKind } from "./structure"
//   import { infoStringToFiletype, type MarkdownCodeBlockRenderer } from "@romatui/core"
//   import { useRenderer } from "@romatui/solid"
//   import { useClient } from "../context/client"
//   import { useData } from "../context/data"
//   import { Keymap } from "../context/keymap"
//   import { useRoute } from "../context/route"
//   import { useTuiApp, useTuiPaths } from "../context/runtime"
//   import { useLocation } from "../context/location"
//   import { useThemes } from "../context/theme"
//   import { DialogAlert } from "../ui/dialog-alert"
//   import { DialogConfirm } from "../ui/dialog-confirm"
//   import { DialogPrompt } from "../ui/dialog-prompt"
//   import { DialogSelect } from "../ui/dialog-select"
//   import { useDialog } from "../ui/dialog"
//   import { useToast } from "../ui/toast"
//   import { useAttention } from "../context/attention"
//   import { useStorage } from "../context/storage"
//   import { useSessionTabs } from "../context/session-tabs"
//   import { useOptionalPanel } from "../context/panel"
//   import { useLocal } from "../context/local"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Dispose = String /* () => Promise<void> */; // original: type Dispose = () => Promise<void>
pub type SlotRender = String /* (input: SlotMap[SlotPath]) => JSX.Element */; // original: type SlotRender = (input: SlotMap[SlotPath]) => JSX.Element
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisteredSlot {
    pub placement: Placement,
    pub render: SlotRender,
}
pub type Registry = String; // original interface had only unsupported members
pub fn usePluginHost() {
    // return {
    //     owner: getOwner(),
    //     renderer: useRenderer(),
    //     client: useClient(),
    //     data: useData(),
    //     route: useRoute(),
    //     keymap: Keymap.use(),
    //     shortcuts: Keymap.useShortcuts(),
    //     keymapState: Keymap.useState(),
    //     app: useTuiApp(),
    //     paths: useTuiPaths(),
    //     location: useLocation(),
    //     themes: useThemes(),
    //     dialog: useDialog(),
    //     toast: useToast(),
    //     attention: useAttention(),
    //     storage: useStorage(),
    //     sessionTabs: useSessionTabs(),
    //     panel: useOptionalPanel(),
    //     local: useLocal(),
    //   }
}
// Original TypeScript signature (returns Context).
pub fn createPluginContext(_input______host__ReturnType_typeof_usePluginHost____id__string___options__Readonly_Record_string__any_____undefined___owned__Dispose_____registry__Registry__: String) {
    // const host = input.host
    //   input.owned.push(async () => host.panel?.release(input.id))
    //   let context: Context
    //   let claims = 0
    //   // Every dialog and registered render is wrapped so plugin components can
    //   // reach their own context through usePlugin().
    //   const provide = (render: () => JSX.Element) => (
    //     <PluginContextProvider value={context}>{render()}</PluginContextProvider>
    //   )
    //   const dialogApi = createDialogApi(host.dialog, (render) => (
    //     <PluginBoundary id={input.id} where="dialog" onCrash={() => host.dialog.clear()}>
    //       {provide(render)}
    //     </PluginBoundary>
    //   ))
    //   const toastApi: Toast = {
    //     show(options) {
    //       const toast = {
    //         title: options.title,
    //         message: options.message,
    //         variant: options.variant ?? "info",
    //         duration: options.duration,
    //       }
    //       const sessionID = options.sessionID
    //       if (sessionID === undefined) {
    //         host.toast.show(toast)
    //         return
    //       }
    //       const route = host.route.data
    //       if (route.type === "session" && host.data.session.root(route.sessionID) === host.data.session.root(sessionID)) {
    //         host.toast.show(toast)
    //         return
    //       }
    //       host.toast.show({
    //         ...toast,
    //         title: toast.title ?? host.data.session.get(sessionID)?.title,
    //         action: { label: "Open", run: () => host.route.navigate({ type: "session", sessionID }) },
    //       })
    //     },
    //   }
    //   // Unregistering after deactivation is a no-op: deactivate already resets
    //   // the registration's routes and slots wholesale.
    //   const registration = (kind: "routes" | "slots" | "markdown", name: string) => {
    //     let registered = true
    //     const unregister = () => {
    //       if (!registered) return
    //       registered = false
    //       if (!input.registry.active()) return
    //       input.registry.remove(kind, name)
    //     }
    //     input.owned.push(async () => unregister())
    //     return unregister
    //   }
    //   let cleanups: Set<() => void> | undefined = new Set()
    //   input.owned.push(async () => {
    //     const active = cleanups
    //     cleanups = undefined
    //     active?.forEach((dispose) => dispose())
    //   })
    //   context = {
    //     options: input.options ?? {},
    // // ... (truncated 146 lines)
}
pub fn createDialogApi(_dialog: String /* ReturnType<typeof useDialog> */, _provide: String /* (render: () => JSX.Element) => JSX.Element */) {
    // const api: Dialog = {
    //     show(render, onClose) {
    //       dialog.replace(() => provide(render), onClose)
    //     },
    //     set(options) {
    //       dialog.setSize(options.size ?? "medium")
    //       dialog.setCentered(options.centered ?? false)
    //     },
    //     clear() {
    //       dialog.clear()
    //     },
    //     alert(options) {
    //       return new Promise<void>((resolve) => {
    //         const done = settle(resolve)
    //         api.show(() => <DialogAlert title={options.title} message={options.message} onConfirm={done} />, done)
    //       })
    //     },
    //     confirm(options) {
    //       return new Promise<boolean | undefined>((resolve) => {
    //         const done = settle(resolve)
    //         api.show(
    //           () => (
    //             <DialogConfirm
    //               title={options.title}
    //               message={options.message}
    //               label={options.label}
    //               onConfirm={() => done(true)}
    //               onCancel={() => done(false)}
    //             />
    //           ),
    //           () => done(undefined),
    //         )
    //       })
    //     },
    //     prompt(options) {
    //       return new Promise<string | undefined>((resolve) => {
    //         const done = settle(resolve)
    //         api.show(
    //           () => (
    //             <DialogPrompt
    //               title={options.title}
    //               description={options.description ? () => <text>{options.description}</text> : undefined}
    //               placeholder={options.placeholder}
    //               value={options.value}
    //               onConfirm={(value) => {
    //                 done(value)
    //                 api.clear()
    //               }}
    //             />
    //           ),
    //           () => done(undefined),
    //         )
    //       })
    //     },
    //     select<Value>(options: DialogSelectOptions<Value>) {
    //       return new Promise<Value | undefined>((resolve) => {
    //         const done = settle<Value | undefined>(resolve)
    //         const search = options.search
    //         const id = createUniqueId()
    //         api.show(
    // // ... (truncated 37 lines)
}
pub fn PluginBoundary(_props: String /* ParentProps<{ id: string; where: string; onCrash?: () => void }> */) {
    // const toast = useToast()
    //   return (
    //     <ErrorBoundary
    //       fallback={(error) => {
    //         // One toast per crash: onMount is untracked, so prop updates while
    //         // the boundary is latched cannot re-toast.
    //         onMount(() => {
    //           toast.show({
    //             variant: "error",
    //             title: "Plugin",
    //             message: `${props.id} crashed in ${props.where}: ${errorMessage(error)}`,
    //           })
    //           props.onCrash?.()
    //         })
    //         return null
    //       }}
    //     >
    //       <PluginOutput>{props.children}</PluginOutput>
    //     </ErrorBoundary>
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Slot inputs erased to their union: the registry stores one render shape
// regardless of which path a claim targets.
// A registered claim as stored by the plugin provider's registry.
const placements = ["prepend", "append", "before", "after", "replace"] as const satisfies readonly PlacementKind[]

// The provider's registration store, narrowed to what a plugin context needs:
// route/slot registration lands there, but ordering and lifecycle stay owned
// by the provider.
// The host services a plugin context adapts. Collected once by the provider
// (hooks must run during component setup) and shared by every activation.


// Build the API surface handed to one plugin activation: host services
// adapted to the plugin contract, with everything registered through it
// unwinding via `owned` when the activation is disposed.

        // order within the plugin is registration order.
        const key = `slot#${claims++}`
        // Exactly one placement kind, enforced at runtime for untyped plugins.
        const kinds = placements.filter((item) => value[item] !== undefined)
        if (kinds.length !== 1) throw new Error("Slot claim requires exactly one placement key")
        const kind = kinds[0]
        input.registry.set("slots", key, {
          placement: { kind, target: value[kind] as string },
          // The registration map erases the path-specific input type.
          render: (slotInput) => provide(() => (value.render as SlotRender)(slotInput)),
        })
        return registration("slots", key)
      },
    },
  }
  return context
}

// A dialog promise must settle exactly once even when confirm and close
// callbacks both fire.
function settle<T>(resolve: (value: T) => void) {
  let settled = false
  return (value: T) => {
    if (settled) return
    settled = true
    resolve(value)
  }
}



// Contain render-time plugin crashes: a throwing slot, route or dialog must not
// take down the app or the other plugins. The crash surfaces as one error toast.


// Bare text is only valid under <text>. Left to the host's insert, it would
// throw outside the boundary and crash the app, so reject it here instead.
function PluginOutput(props: ParentProps) {
  const output = children(() => props.children)
  const nodes = createMemo(() => {
    const resolved = output.toArray()
    if (resolved.some((node) => typeof node === "string" || typeof node === "number"))
      throw new Error("rendered bare text; wrap it in <text>")
    return resolved
  })
  return <>{nodes()}</>
}"#;

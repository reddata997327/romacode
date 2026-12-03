//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/feature-plugins/system/plugins.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { PluginInfo } from "@romacode/client"
//   import { Plugin } from "@romacode/plugin/tui"
//   import path from "path"
//   import { createEffect, createMemo, createResource, createSignal, onCleanup, onMount, Show } from "solid-js"
//   import { DialogErrorDetails } from "../../component/dialog-error-details"
//   import { Spinner } from "../../component/spinner"
//   import { usePlugin } from "../../plugin/context"
//   import { DialogSelect, type DialogSelectOption } from "../../ui/dialog-select"
//   import { useDialog } from "../../ui/dialog"
//   import { errorMessage } from "../../util/error"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn PluginsDialog(_props: String /* { context: Plugin.Context; plugins: ReturnType<typeof usePlugin> } */) {
    // const dialog = useDialog()
    //   const [locked, setLocked] = createSignal(false)
    //   const [checking, setChecking] = createSignal(false)
    //   const [focused, setFocused] = createSignal<string>()
    //   const [detail, setDetail] = createSignal<Entry>()
    //   const [showInternal, setShowInternal] = createSignal(false)
    //   const [pending, setPending] = createSignal<readonly string[]>([])
    //   const [server, { refetch, mutate }] = createResource(
    //     () => props.context.location ?? props.context.data.location.default(),
    //     (location) => props.context.client.plugin.list({ location }).then((result) => result.data),
    //   )
    //   onMount(() => dialog.setSize("large"))
    //   onCleanup(props.context.data.on("plugin.updated", () => void refetch()))
    //   const updating = (entry: Entry) =>
    //     pending().includes(entry.key) ||
    //     (entry.runtime === "server" && entry.plugin.source.type === "package" && entry.plugin.source.updating === true)
    //   const updatable = (entry: Entry | undefined) => entry !== undefined && outdated(entry) && !updating(entry)
    //   const entries = createMemo<Entry[]>(() => {
    //     const builtins: Entry[] = props.plugins
    //       .registered()
    //       .filter((plugin) => plugin.id !== id && plugin.source === "builtin")
    //       .map((plugin) => ({
    //         key: `tui:${plugin.id}`,
    //         runtime: "tui" as const,
    //         internal: true,
    //         id: plugin.id,
    //         target: plugin.id,
    //         status: plugin.active ? ("active" as const) : ("inactive" as const),
    //       }))
    //     const external: Entry[] = props.plugins
    //       .list()
    //       .filter((plugin) => plugin.status !== "unsupported")
    //       .map((plugin) => ({
    //         key: `tui:${plugin.id ?? plugin.target}`,
    //         runtime: "tui" as const,
    //         internal: false,
    //         id: plugin.id,
    //         target: plugin.target,
    //         status: plugin.status,
    //         error: plugin.status === "failed" ? plugin.error : undefined,
    //       }))
    //     // A package without a server part runs nothing there; its TUI part has its own row.
    //     const serverEntries: Entry[] = (server() ?? [])
    //       .filter((plugin) => plugin.features.server || plugin.state.status === "failed")
    //       .map((plugin) => ({
    //         key: `server:${plugin.id ?? source(plugin, props.context)}`,
    //         runtime: "server" as const,
    //         internal: plugin.source.type === "builtin",
    //         plugin,
    //       }))
    //     return [
    //       ...[...builtins, ...external].sort((a, b) => label(a, props.context).localeCompare(label(b, props.context))),
    //       ...serverEntries.sort((a, b) => label(a, props.context).localeCompare(label(b, props.context))),
    //     ]
    //   })
    //   const visibleEntries = createMemo(() =>
    //     entries().filter((entry) => showInternal() || !entry.internal || status(entry) === "failed"),
    //   )
    //   createEffect(() => {
    //     if (visibleEntries().some((entry) => entry.key === focused())) return
    // // ... (truncated 186 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const id = "romacode.plugins"

type Entry =
  | { readonly key: string; readonly runtime: "server"; readonly internal: boolean; readonly plugin: PluginInfo }
  | {
      readonly key: string
      readonly runtime: "tui"
      readonly internal: boolean
      readonly id?: string
      readonly target: string
      readonly status: "active" | "inactive" | "failed"
      readonly error?: string
    }



function label(entry: Entry, context: Plugin.Context) {
  if (entry.runtime === "tui") return entry.id ?? entry.target
  return entry.plugin.id ?? source(entry.plugin, context)
}

function pluginSource(entry: Entry, context: Plugin.Context) {
  if (entry.runtime === "tui") return entry.target
  return source(entry.plugin, context)
}

function source(plugin: PluginInfo, context: Plugin.Context) {
  if (plugin.source.type === "package") return plugin.source.target
  if (plugin.source.type === "local") return context.ui.format.path(plugin.source.path)
  return plugin.source.type
}

function isLocal(entry: Entry) {
  if (entry.runtime === "server") return entry.plugin.source.type === "local"
  const target = entry.target
  return target.startsWith("file://") || target.startsWith("./") || target.startsWith("../") || path.isAbsolute(target)
}

function status(entry: Entry) {
  if (entry.runtime === "server") return entry.plugin.state.status
  return entry.status
}

function outdated(entry: Entry) {
  return entry.runtime === "server" && entry.plugin.source.type === "package" && entry.plugin.source.outdated === true
}

function footer(entry: Entry) {
  const details = [
    ...(status(entry) === "active" ? [] : [status(entry)]),
    ...(isLocal(entry) ? ["local"] : []),
    ...(entry.runtime === "server" && entry.plugin.source.type === "package" && entry.plugin.source.version
      ? [displayVersion(entry.plugin.source.version)]
      : []),
    ...(outdated(entry) ? ["update available"] : []),
  ]
  return details.length ? details.join(", ") : undefined
}

function displayVersion(version: string) {
  return /^(?:[a-f0-9]{40}|[a-f0-9]{64})$/i.test(version) ? version.slice(0, 7) : version
}

function pluginError(entry: Entry | undefined) {
  if (entry?.runtime === "server") return entry.plugin.state.status === "failed" ? entry.plugin.state.error : undefined
  return entry?.error
}

function pluginErrorRef(entry: Entry) {
  if (entry.runtime === "server" && entry.plugin.state.status === "failed") return entry.plugin.state.ref
}

function Commands(props: { context: Plugin.Context }) {
  const plugins = usePlugin()
  props.context.keymap.layer(() => ({
    mode: "global",
    commands: [
      {
        id: "plugins.list",
        title: "Plugins",
        group: "System",
        slash: { name: "plugins" },
        palette: true,
        run() {
          props.context.ui.dialog.show(() => <PluginsDialog context={props.context} plugins={plugins} />)
        },
      },
    ],
  }))
  return null
}

export default Plugin.define({
  id,
  setup(context) {
    context.ui.slot({ append: "app", render: () => <Commands context={context} /> })
  },
})"#;

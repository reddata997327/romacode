//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/plugin/context.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { PluginInfo } from "@romacode/client"
//   import type { Plugin } from "@romacode/plugin/tui"
//   import type { MarkdownCodeBlockRenderer, MarkdownOptions } from "@opentui/core"
//   import {
//   import path from "path"
//   import { stat } from "fs/promises"
//   import { fileURLToPath } from "url"
//   import type { Page } from "@romacode/plugin/tui/context"
//   import { Host } from "@romacode/plugin/host"
//   import { resolveSlots, type Claim } from "./structure"
//   import { createStore, produce, reconcile as reconcileStore, unwrap } from "solid-js/store"
//   import { isDeepEqual } from "remeda"
//   import "#runtime-plugin-support"
//   import { useConfig } from "../config"
//   import { useTuiLifecycle } from "../context/runtime"
//   import { useClient } from "../context/client"
//   import { useData } from "../context/data"
//   import { errorMessage } from "../util/error"
//   import { createPluginContext, usePluginHost, type Dispose, type RegisteredSlot, type SlotRender } from "./api"
//   import { createSourceWatcher } from "./watch"
//   import { discoverPluginTargets, localSource, mergePluginTargets } from "./discovery"
//   import { createPluginSources } from "./source"
//   import { isMissingPath } from "../util/config-directories"
//   import { createMarkdownRenderer } from "./markdown"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PackageSource {
    pub prepare: String /* (spec: string, install?: boolean) => Promise<Host.Target> */,
}
// (translation of export `PluginProvider` fell back to source preservation: ';')
pub const PLUGINPROVIDER_ORIGINAL: &str = r#"export function PluginProvider(props: ParentProps<{ packages: PackageSource;"#;
pub fn usePlugin() {
    // const value = useContext(PluginContext)
    //   if (!value) throw new Error("PluginProvider is missing")
    //   return value
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type State =
  | { readonly target: string; readonly id: string; readonly status: "active" | "inactive" }
  | { readonly target: string; readonly status: "unsupported" }
  | { readonly target: string; readonly id?: string; readonly status: "failed"; readonly error: string }

type RegisteredPlugin = {
  readonly id: string
  readonly source: "builtin" | "external"
  readonly active: boolean
}

type Value = {
  readonly ready: () => boolean
  readonly list: () => ReadonlyArray<State>
  readonly server: () => readonly PluginInfo[]
  readonly registered: () => ReadonlyArray<RegisteredPlugin>
  readonly route: (id: string, name: string) => Page["render"] | undefined
  readonly slots: {
    // A mounted <Slot> instance registers its path; the disposer unregisters.
    readonly register: (path: string) => () => void
    readonly resolved: () => ReturnType<typeof resolveSlots<SlotRender>>
  }
  readonly markdown: () => MarkdownOptions["renderBlock"]
  readonly activate: (id: string) => Promise<boolean>
  readonly deactivate: (id: string) => Promise<boolean>
}

type Registration = {
  plugin: Plugin.Definition
  source: RegisteredPlugin["source"]
  target?: string
  version: string
  options?: Readonly<Record<string, any>>
  active: boolean
  routes: Record<string, Page>
  slots: Record<string, RegisteredSlot>
  markdown: Record<string, MarkdownCodeBlockRenderer>
  cleanups: Dispose[]
}

// One entry of the desired plugin generation produced by the resolve phase.
type Desired = Pick<Registration, "plugin" | "source" | "target" | "version" | "options"> & { enabled: boolean }
type Trace = <T>(stage: string, tags: LogTags, task: () => Promise<T>) => Promise<T>

const PluginContext = createContext<Value>()

 directories: string[] }>) {
  const host = usePluginHost()
  const log = useLog({ component: "plugin" })
  const config = useConfig()
  const lifecycle = useTuiLifecycle()
  const client = useClient()
  const data = useData()
  const [serverPlugins, setServerPlugins] = createSignal<readonly PluginInfo[]>([])
  const serverTuiPlugins = createMemo(() =>
    serverPlugins().filter(
      (plugin): plugin is PluginInfo & { readonly source: { readonly type: "package" } | { readonly type: "local" } } =>
        plugin.state.status === "active" &&
        plugin.features.tui === true &&
        (plugin.source.type === "package" || plugin.source.type === "local"),
    ),
  )
  const directory = config.path ? path.dirname(config.path) : process.cwd()
  const [store, setStore] = createStore({
    ready: false,
    states: [] as ReadonlyArray<State>,
    registrations: {} as Record<string, Registration>,
  })
  // One save can emit several watch events. Remember setup failures so those
  // events do not repeatedly tear down and restore the last good generation.
  const setupFailures = new Map<string, { version: string; options: Registration["options"]; error: string }>()
  let operationID = 0
  const trace: Trace = (stage, tags, task) => {
    const id = ++operationID
    const started = Date.now()
    log.debug("plugin operation started", { id, stage, ...tags })
    const stalled = setTimeout(
      () => log.warn("plugin operation stalled", { id, stage, elapsedMs: Date.now() - started, ...tags }),
      5_000,
    )
    return task()
      .then(
        (value) => {
          log.debug("plugin operation completed", { id, stage, durationMs: Date.now() - started, ...tags })
          return value
        },
        (error) => {
          log.warn("plugin operation failed", {
            id,
            stage,
            durationMs: Date.now() - started,
            error: errorMessage(error),
            ...tags,
          })
          throw error
        },
      )
      .finally(() => clearTimeout(stalled))
  }
  const markdown = createMarkdownRenderer(() =>
    Object.values(store.registrations).flatMap((registration) => (registration.active ? [registration.markdown] : [])),
  )
  const clearContributions = (id: string) => {
    setStore("registrations", id, "routes", reconcileStore({}))
    setStore("registrations", id, "slots", reconcileStore({}))
    setStore("registrations", id, "markdown", reconcileStore({}))
  }

  const activate = async (id: string) => {
    const item = store.registrations[id]
    if (!item) return false
    await deactivate(id)
    batch(() => {
      clearContributions(id)
      setStore("registrations", id, "cleanups", [])
    })
    const owned: Dispose[] = []
    const context = createPluginContext({
      host,
      id,
      options: item.options,
      owned,
      registry: {
        has: (kind, name) => Boolean(store.registrations[id]?.[kind][name]),
        set: (
          kind: "routes" | "slots" | "markdown",
          name: string,
          value: Page | RegisteredSlot | MarkdownCodeBlockRenderer,
        ) => setStore("registrations", id, kind, name, () => value),
        remove: (kind, name) =>
          setStore(
            "registrations",
            produce((registrations) => {
              if (!registrations[id]) return
              delete registrations[id][kind][name]
            }),
          ),
        active: () => Boolean(store.registrations[id]?.active),
      },
    })
    const cleanup = await trace("setup", { plugin: id, target: item.target }, () =>
      setup(item.plugin, context, owned),
    ).catch((error) => {
      clearContributions(id)
      if (item.target)
        setupFailures.set(item.target, {
          version: item.version,
          options: snapshotOptions(item.options),
          error: errorMessage(error),
        })
      throw error
    })
    if (cleanup) owned.push(async () => cleanup())
    if (item.target && sameGeneration(setupFailures.get(item.target), item)) setupFailures.delete(item.target)
    batch(() => {
      setStore("registrations", id, "cleanups", owned)
      setStore("registrations", id, "active", true)
      setStore("states", (items) =>
        items.map((state) =>
          "id" in state && state.id "#;

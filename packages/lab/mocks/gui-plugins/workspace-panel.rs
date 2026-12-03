//! Rust counterpart of the TypeScript module `romacode/packages/lab/mocks/gui-plugins/workspace-panel.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { QueryClient, QueryClientProvider } from "@tanstack/solid-query"
//   import { File } from "@romacode/session-ui/file"
//   import { FileComponentProvider } from "@romacode/ui/context/file"
//   import { Show, createMemo, createSignal, type Accessor } from "solid-js"
//   import { createStore, produce } from "solid-js/store"
//   import { PluginHostProvider, usePluginHost } from "@/runtime/plugin/host"
//   import { Contribution, PluginStyles } from "@/runtime/plugin/render"
//   import { persistedHandle } from "@/runtime/plugin/stores"
//   import { builtins } from "../../../gui-plugins/src/renderer"
//   import { fileTabId } from "../../../gui-plugins/src/file/path"
//   import { BuiltinPanel, type BuiltinLayout } from "../../../plugin/src/gui/builtin"
//   import { PanelContext } from "../../../plugin/src/gui/host"
//   import type { ComposerDelivery, Layout, PanelFrame, Storage } from "../../../plugin/src/gui"
//   import { createLabHostApis } from "../../src/plugin"
//   import { createWorkspace, type ChangesScenario } from "./workspace"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum CommentDelivery {
    Send,
    Steer,
    Queue,
    Unavailable,
}
impl CommentDelivery {
    pub fn as_str(&self) -> &'static str {
        match self {
            CommentDelivery::Send => "Send",
            CommentDelivery::Steer => "Steer",
            CommentDelivery::Queue => "Queue",
            CommentDelivery::Unavailable => "Unavailable",
        }
    }
}
pub fn WorkspacePanel(_props______plugin___file_____review____path___string___scenario___ChangesScenario_______How_the_composer_would_send_a_comment_now__Defaults_to_Unavailable_______delivery___CommentDelivery__: String) {
    // const workspace = createWorkspace(props.scenario ?? "Changes", () => commentDelivery(props.delivery))
    //
    //   if (props.path?.includes("/")) workspace.screen.file.tree.expand(props.path.slice(0, props.path.lastIndexOf("/")))
    //
    //   const apis = createLabHostApis("web")
    //
    //   const [tab, setTab] = createSignal(
    //     props.plugin === "review" ? "changes" : props.path ? fileTabId(workspace.screen.file, props.path) : "open",
    //   )
    //
    //   const [width, setWidth] = createSignal(280)
    //
    //   const [opened, setOpened] = createSignal(true)
    //
    //   const [side, setSide] = createSignal<"start" | "end">("start")
    //
    //   const frame: PanelFrame = {
    //     visible: () => true,
    //     present: () => true,
    //     placement: () => "side",
    //     reserve: () => false,
    //     animate: () => false,
    //     sidebar: {
    //       opened,
    //       width,
    //       resize: setWidth,
    //       toggle: () => setOpened((value) => !value),
    //       transition: () => false,
    //       side,
    //       move: setSide,
    //     },
    //     open: () => [tab()],
    //   }
    //
    //   const scroll = new Map<string, ReturnType<Layout["scroll"]["get"]>>()
    //
    //   const layout: BuiltinLayout = {
    //     fitsSide: () => true,
    //     narrow: () => false,
    //     ready: () => true,
    //     open: (key) => setTab(key.slice(key.indexOf(":") + 1)),
    //     state: (key) => (key === `${props.plugin}:${tab()}` ? "active" : "closed"),
    //     stored: frame.open,
    //     sidebar: frame.sidebar,
    //     side: { opened: () => true, toggle() {}, menu: () => [], width: () => undefined, resize() {} },
    //     scroll: { get: (_session, key) => scroll.get(key), set: (_session, key, value) => scroll.set(key, value) },
    //     close() {},
    //     toggle() {},
    //     hide() {},
    //     settings() {},
    //     project() {},
    //     draft() {},
    //     command() {},
    //   }
    //
    //   const query = new QueryClient()
    //
    //   return (
    //     <QueryClientProvider client={query}>
    //       <PluginHostProvider
    // // ... (truncated 32 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { ChangesScenario } from "./workspace"

/** The composer delivery a page's Delivery control names. */
function commentDelivery(value: CommentDelivery | undefined): ComposerDelivery | undefined {
  if (value === "Send") return "send"

  if (value === "Steer") return "steer"

  if (value === "Queue") return "queue"
}

const plugins = builtins.filter((plugin) => ["file", "review", "microsoft-office"].includes(plugin.id))

// Each page owns one window and one session. The host opens each declared store once; every write stays in memory.
const storage: Storage = {
  store(_key, options) {
    const [store, set] = createStore(structuredClone(options.initial))

    return persistedHandle({ store, set, init: undefined })
  },
  memory(_key, options) {
    const [store, set] = createStore(structuredClone(options.initial))

    return [store, (mutate) => set(produce(mutate))]
  },
  remove() {},
}

/** Mounts the panels contributed by the built-ins with their normal cross-plugin contracts and lazy viewers. */


function MountedPanel(props: { plugin: string; tab: Accessor<string>; workspace: ReturnType<typeof createWorkspace> }) {
  const host = usePluginHost()

  const panel = createMemo(() => host.items(BuiltinPanel).find((item) => item.plugin === props.plugin)?.value)

  return (
    <Show when={panel()} keyed>
      {(panel) => {
        const tab = createMemo(() =>
          panel.list({ ...props.workspace, open: [props.tab()] }).find((item) => item.id === props.tab()),
        )

        return (
          <Show when={tab()}>
            {(tab) => (
              <Contribution plugin={props.plugin}>
                {() =>
                  panel.render({
                    ...props.workspace,
                    get tab() {
                      return tab()
                    },
                  })
                }
              </Contribution>
            )}
          </Show>
        )
      }}
    </Show>
  )
}"#;

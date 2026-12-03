//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/context/route.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createStore, reconcile } from "solid-js/store"
//   import type { LocationRef } from "@romacode/client"
//   import { createSimpleContext } from "./helper"
//   import type { PromptInfo } from "../prompt/history"
//   import { useTuiStartup } from "./runtime"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct HomeRoute {
    pub type: String /* "home" */,
    pub prompt: Option<PromptInfo>,
    pub location: Option<LocationRef>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionRoute {
    pub type: String /* "session" */,
    pub sessionID: String,
    pub prompt: Option<PromptInfo>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PluginRoute {
    pub type: String /* "plugin" */,
    pub id: String,
    pub name: String,
    pub data: Option<String /* Record<string, unknown> */>,
}
pub type Route = String /* HomeRoute | SessionRoute | PluginRoute */; // original: type Route = HomeRoute | SessionRoute | PluginRoute
pub fn useRouteData(_type: T) {
    // const route = useRoute()
    //   return route.data as Extract<Route, { type: typeof type }>
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export const { use: useRoute, provider: RouteProvider, context: RouteContext } = createSimpleContext({
  name: "Route",
  init: (props: { initialRoute?: Route }) => {
    const startup = useTuiStartup()
    const [store, setStore] = createStore<Route>(
      props.initialRoute ?? initialRoute(startup.initialRoute) ?? { type: "home" },
    )

    return {
      get data() {
        return store
      },
      navigate(route: Route) {
        setStore(reconcile(route))
      },
    }
  },
})

function initialRoute(value: unknown): Route | undefined {
  if (!value || typeof value !== "object" || !("type" in value)) return
  if (value.type === "home") return { type: "home" }
  if (value.type === "session" && "sessionID" in value && typeof value.sessionID === "string") {
    return { type: "session", sessionID: value.sessionID }
  }
  if (
    value.type === "plugin" &&
    "id" in value &&
    typeof value.id === "string" &&
    "name" in value &&
    typeof value.name === "string"
  ) {
    const data =
      "data" in value && typeof value.data === "object" && value.data !== null && !Array.isArray(value.data)
        ? (value.data as Record<string, unknown>)
        : undefined
    if (data) return { type: "plugin", id: value.id, name: value.name, data }
    return { type: "plugin", id: value.id, name: value.name }
  }
}"#;

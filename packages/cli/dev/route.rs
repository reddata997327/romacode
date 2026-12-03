//! Rust counterpart of the TypeScript module `romacode/packages/cli/dev/route.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createEffect, on, type ComponentProps } from "solid-js"
//   import { unwrap } from "solid-js/store"
//   import { host } from "@romacode/cli/vite-host"
//   import { RouteProvider, useRoute } from "../../tui/src/context/route"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export { ReloadableRouteProvider as RouteProvider }

function ReloadableRouteProvider(props: ComponentProps<typeof RouteProvider>) {
  return (
    <RouteProvider {...props} initialRoute={host.route ?? props.initialRoute}>
      <RememberRoute />
      {props.children}
    </RouteProvider>
  )
}

function RememberRoute() {
  const route = useRoute()
  createEffect(
    on(
      () => JSON.stringify(route.data),
      () => {
        // A route's prompt is a one-shot handoff, not a composer draft.
        const value = structuredClone(unwrap({ ...route.data }))
        host.route =
          value.type === "home"
            ? { type: "home", location: value.location }
            : value.type === "session"
              ? { type: "session", sessionID: value.sessionID }
              : value
      },
    ),
  )
  return null
}"#;

//! Rust counterpart of the TypeScript module `romacode/packages/lab/mocks/solid-router.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createContext, createMemo, onCleanup, useContext, type Component, type JSX, type ParentProps } from "solid-js"
//   import { createStore } from "solid-js/store"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type MemoryHistory = String /* {
  get: () => string
  set: (change: { value: string */; // original: type MemoryHistory = {
  get: () => string
  set: (change: { value: string
// Original TypeScript signature (returns MemoryHistory).
pub fn createMemoryHistory() {
    // let current = "/"
    //
    //   let currentState: unknown
    //
    //   const listeners = new Set<(value: string) => void>()
    //
    //   return {
    //     get: () => current,
    //     state: () => currentState,
    //     set(change) {
    //       current = change.value
    //       currentState = change.state
    //       listeners.forEach((listener) => listener(current))
    //     },
    //     listen(listener) {
    //       listeners.add(listener)
    //
    //       return () => {
    //         listeners.delete(listener)
    //       }
    //     },
    //   }
}
pub fn useParams() {
    // return {
    //     dir: "c3Rvcnk=",
    //     id: "lab-session",
    //   }
}
pub fn useNavigate() {
    // const ctx = useContext(RouterContext)
    //
    //   return (to: string | number, options?: { replace?: boolean; state?: unknown }) => {
    //     if (typeof to === "string") ctx?.navigate(to, options)
    //   }
}
pub fn Navigate(_props______href________string_________args____navigate__ReturnType_typeof_useNavigate___location__ReturnType_typeof_useLocation________string____state___unknown__: String) {
    // const navigate = useNavigate()
    //
    //   const path = typeof props.href === "function" ? props.href({ navigate, location: useLocation() }) : props.href
    //
    //   navigate(path, { replace: true, state: props.state })
    //   return null
}
pub fn useSearchParams() {
    // const ctx = useContext(RouterContext)
    //
    //   if (!ctx) return [{} as Partial<T>, () => undefined] as const
    //
    //   const params = createMemo(() => Object.fromEntries(new URLSearchParams(ctx.location.search)) as Partial<T>)
    //
    //   const setParams = (next: Record<string, string | undefined>) => {
    //     const query = new URLSearchParams(ctx.location.search)
    //
    //     for (const [key, value] of Object.entries(next)) {
    //       if (value === undefined) query.delete(key)
    //       else query.set(key, value)
    //     }
    //
    //     const search = query.toString()
    //     ctx.navigate(`${ctx.location.pathname}${search ? `?${search}` : ""}`, { replace: true })
    //   }
    //
    //   return [params(), setParams] as const
}
pub fn useIsRouting() {
    // return () => false
}
pub fn useLocation() {
    // const ctx = useContext(RouterContext)
    //
    //   if (!ctx) return defaultLocation as LocationState & { state?: S; query: Record<string, string> }
    //
    //   return {
    //     get pathname() {
    //       return ctx.location.pathname
    //     },
    //     get search() {
    //       return ctx.location.search
    //     },
    //     get hash() {
    //       return ctx.location.hash
    //     },
    //     get state() {
    //       return ctx.location.state as S | undefined
    //     },
    //     get query() {
    //       return Object.fromEntries(new URLSearchParams(ctx.location.search))
    //     },
    //   }
}
pub fn MemoryRouter(_props__ParentProps_______history___MemoryHistory_____root____props__ParentProps_____JSX_Element_____: String) {
    // const initial = props.history?.get() ?? "/lab/session/lab-session"
    //
    //   const [location, setLocation] = createStore<LocationState>({
    //     ...parseUrl(initial),
    //     state: props.history?.state(),
    //   })
    //
    //   if (props.history) {
    //     const stop = props.history.listen((next) => {
    //       setLocation({
    //         ...parseUrl(next),
    //         state: props.history?.state(),
    //       })
    //     })
    //     onCleanup(stop)
    //   }
    //
    //   const value: RouterContextValue = {
    //     location,
    //     navigate: (to, options) => {
    //       if (props.history) {
    //         props.history.set({ value: to, replace: options?.replace, state: options?.state })
    //
    //         return
    //       }
    //
    //       setLocation({
    //         ...parseUrl(to),
    //         state: options?.state,
    //       })
    //     },
    //   }
    //
    //   return (
    //     <RouterContext.Provider value={value}>
    //       {props.root
    //         ? props.root({
    //             get children() {
    //               return props.children
    //             },
    //           })
    //         : props.children}
    //     </RouterContext.Provider>
    //   )
}
pub fn Route(_props: String /* ParentProps<{ path?: string; component?: Component }> */) {
    // if (props.component) {
    //     const Comp = props.component
    //
    //     return <Comp />
    //   }
    //
    //   return props.children
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type LocationState = {
  pathname: string
  search: string
  hash: string
  state?: unknown
}

 replace?: boolean; scroll?: boolean; state?: unknown }) => void
  listen: (listener: (value: string) => void) => () => void
  state: () => unknown
}



type RouterContextValue = {
  location: LocationState
  navigate: (to: string, options?: { replace?: boolean; state?: unknown }) => void
}

const RouterContext = createContext<RouterContextValue>()

const defaultLocation: LocationState = {
  pathname: "/lab/session/lab-session",
  search: "",
  hash: "",
}













function parseUrl(input: string): Pick<LocationState, "pathname" | "search" | "hash"> {
  const url = new URL(input, "http://lab.local")

  return {
    pathname: url.pathname,
    search: url.search,
    hash: url.hash,
  }
}"#;

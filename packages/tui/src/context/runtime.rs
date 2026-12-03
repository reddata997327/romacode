//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/context/runtime.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createComponent, createContext, type JSX, useContext } from "solid-js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type TuiHighlight = String /* Readonly<{
  title: string
  body: string
}> */; // original: type TuiHighlight = Readonly<{
  title: string
  body: string
}>
pub type TuiApp = String /* Readonly<{
  name: string
  version: string
  channel: string
  /** The current release's highlights, embedded only in stable release builds. 
  highlights?: ReadonlyArray<TuiHighlight>
}> */; // original: type TuiApp = Readonly<{
  name: string
  version: string
  channel: string
  /** The current release's highlights, embedded only in stable release builds. 
  highlights?: ReadonlyArray<TuiHighlight>
}>
pub type TuiPaths = String /* Readonly<{
  cwd: string
  home: string
  state: string
  worktree: string
}> */; // original: type TuiPaths = Readonly<{
  cwd: string
  home: string
  state: string
  worktree: string
}>
pub type TuiTerminalEnvironment = String /* Readonly<{
  platform: string
  variables?: Readonly<Record<string, string>>
  // The server runs on this machine, so it can read file paths from this terminal.
  localServer?: boolean
}> */; // original: type TuiTerminalEnvironment = Readonly<{
  platform: string
  variables?: Readonly<Record<string, string>>
  // The server runs on this machine, so it can read file paths from this terminal.
  localServer?: boolean
}>
pub type TuiStartup = String /* Readonly<{
  initialRoute?: unknown
  skipInitialLoading: boolean
}> */; // original: type TuiStartup = Readonly<{
  initialRoute?: unknown
  skipInitialLoading: boolean
}>
pub type TuiLifecycle = String /* Readonly<{
  add(finalizer: () => Promise<void>): () => void
}> */; // original: type TuiLifecycle = Readonly<{
  add(finalizer: () => Promise<void>): () => void
}>
pub fn TuiPathsProvider(_props: String /* { value: TuiPaths; children: JSX.Element } */) {
    // return provider(PathsContext, props.value, () => props.children)
}
pub fn TuiAppProvider(_props: String /* { value: TuiApp; children: JSX.Element } */) {
    // return provider(AppContext, props.value, () => props.children)
}
pub fn TuiTerminalEnvironmentProvider(_props: String /* { value: TuiTerminalEnvironment; children: JSX.Element } */) {
    // return provider(TerminalEnvironmentContext, props.value, () => props.children)
}
pub fn TuiStartupProvider(_props: String /* { value: TuiStartup; children: JSX.Element } */) {
    // return provider(StartupContext, props.value, () => props.children)
}
pub fn TuiLifecycleProvider(_props: String /* { value: TuiLifecycle; children: JSX.Element } */) {
    // return provider(LifecycleContext, props.value, () => props.children)
}
pub fn useTuiPaths() {
    // return required(PathsContext, "TuiPathsProvider")
}
pub fn useTuiApp() {
    // return required(AppContext, "TuiAppProvider")
}
pub fn useTuiTerminalEnvironment() {
    // return required(TerminalEnvironmentContext, "TuiTerminalEnvironmentProvider")
}
pub fn useTuiStartup() {
    // return required(StartupContext, "TuiStartupProvider")
}
pub fn useTuiLifecycle() {
    // return required(LifecycleContext, "TuiLifecycleProvider")
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const PathsContext = createContext<TuiPaths>()
const AppContext = createContext<TuiApp>()
const TerminalEnvironmentContext = createContext<TuiTerminalEnvironment>()
const StartupContext = createContext<TuiStartup>()
const LifecycleContext = createContext<TuiLifecycle>()

function provider<T>(context: ReturnType<typeof createContext<T>>, value: T, children: () => JSX.Element) {
  return createComponent(context.Provider, {
    value: Object.freeze({ ...value }),
    get children() {
      return children()
    },
  })
}











function required<T>(context: ReturnType<typeof createContext<T>>, name: string) {
  const value = useContext(context)
  if (!value) throw new Error(`${name} is missing`)
  return value
}"#;

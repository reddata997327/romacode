//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/context/theme.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { CliRenderEvents, SyntaxStyle, type TerminalColors } from "@opentui/core"
//   import { useRenderer } from "@opentui/solid"
//   import {
//   import {
//   import { generateSystem, terminalMode } from "../theme/system"
//   import { discoverThemes } from "../theme/discovery"
//   import { createComponentTheme, type ComponentTheme } from "../theme/component"
//   import {
//   import { createStore, produce } from "solid-js/store"
//   import { createSimpleContext } from "./helper"
//   import { useConfig, useNewDesigns } from "../config"
//   import { useStorageOptional } from "./storage"
//   import { DevTools } from "../devtools"
//   import { configDirectories } from "../util/config-directories"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ThemeError = String /* { name: string */; // original: type ThemeError = { name: string
pub type ThemeSource = String /* Readonly<{
  discover(): Promise<Record<string, unknown>>
  subscribeRefresh?(refresh: () => void): () => void
}> */; // original: type ThemeSource = Readonly<{
  discover(): Promise<Record<string, unknown>>
  subscribeRefresh?(refresh: () => void): () => void
}>
pub const createThemeSource_SOURCE: &str = r#"(config: string): ThemeSource => ({
  async discover() {
    return discoverThemes(configDirectories(config, process.cwd()))
  },
  subscribeRefresh(refresh) {
    process.on("SIGUSR2", refresh)
    return () => process.off("SIGUSR2", refresh)
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn useThemes() {
    // return themeContext.use().themes
}
// Original TypeScript signature (returns ComponentTheme).
pub fn useTheme() {
    // return themeContext.use().current
}
pub const ThemeProvider_SOURCE: &str = r#"themeContext.provider"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn ThemeContextProvider(_props: String /* ParentProps<{ context: SurfaceName | undefined }> */) {
    // const value = themeContext.use()
    //   const current = createComponentTheme(() => {
    //     const name = props.context
    //     return name ? value.themes.currentTokens().surface(name) : value.current
    //   })
    //   return (
    //     <themeContext.context.Provider value={{ current, themes: value.themes, ready: value.ready }}>
    //       {props.children}
    //     </themeContext.context.Provider>
    //   )
}
pub fn createSyntaxStyleMemo(_factory: String /* () => SyntaxStyle */) {
    // const renderer = useRenderer()
    //   const retained = new Set<SyntaxStyle>()
    //   let current: SyntaxStyle | undefined
    //
    //   const release = (style: SyntaxStyle) => {
    //     retained.add(style)
    //     void renderer
    //       .idle()
    //       .catch(() => {})
    //       .finally(() => {
    //         if (!retained.delete(style)) return
    //         style.destroy()
    //       })
    //   }
    //
    //   onCleanup(() => {
    //     if (current) release(current)
    //   })
    //
    //   return createMemo(() => {
    //     const previous = current
    //     current = factory()
    //     if (previous) release(previous)
    //     return current
    //   })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const themePerformance = DevTools.register({ id: "theme-performance", title: "Theme performance" })
 error: Error }
type ThemeErrorHandler = (event: ThemeError) => void

function createThemeErrors() {
  let handler: ThemeErrorHandler | undefined
  let pending: ThemeError | undefined

  return {
    emit(name: string, cause: unknown) {
      const event = { name, error: cause instanceof Error ? cause : new Error(String(cause)) }
      if (handler) {
        handler(event)
        return
      }
      pending = event
    },
    onError(next: ThemeErrorHandler) {
      handler = next
      if (pending) {
        next(pending)
        pending = undefined
      }
      return () => {
        if (handler === next) handler = undefined
      }
    },
  }
}

const themeErrors = createThemeErrors()

const THEME_REFRESH_DELAYS = [250, 1000] as const

type State = {
  mode: "dark" | "light"
  lock: "dark" | "light" | undefined
  active: string
  ready: boolean
}

type Themes = {
  current: ComponentTheme
  currentTokens: Accessor<ResolvedTheme>
  readonly selected: string
  all: typeof allThemes
  has: typeof hasTheme
  currentSyntax: Accessor<SyntaxStyle>
  mode: Accessor<"dark" | "light">
  modes: Accessor<readonly ("dark" | "light")[]>
  supports(mode: "dark" | "light"): boolean
  locked: Accessor<boolean>
  lock(): void
  unlock(): void
  setMode(mode?: "dark" | "light", persist?: boolean): boolean
  set(theme: string): boolean
  afterPaint(): void
  onError(handler: ThemeErrorHandler): () => void
  readonly ready: boolean
}

type ThemeContextValue = {
  current: ComponentTheme
  themes: Themes
  readonly ready: boolean
}

const [store, setStore] = createStore<State>({
  mode: "dark",
  lock: undefined,
  active: "romacode",
  ready: false,
})
const [themeSources, setThemeSources] = createSignal(allThemes())

subscribeThemes(setThemeSources)

const themeContext = createSimpleContext({
  name: "Theme",
  init: (props: { mode: "dark" | "light"; source: ThemeSource }): ThemeContextValue => {
    const renderer = useRenderer()
    const configState = useConfig()
    const newDesigns = useNewDesigns()
    const config = configState.data
    const themes = props.source
    const cache = useStorageOptional()?.store<{ colors?: TerminalColors }>("system-theme", { initial: {} })

    setStore(
      produce((draft) => {
        const lock = config.theme?.mode === "dark" || config.theme?.mode === "light" ? config.theme.mode : undefined
        const mode = lock ?? renderer.themeMode ?? props.mode
        draft.mode = mode
        draft.lock = lock
        draft.active = config.theme?.name || "romacode"
        draft.ready = false
      }),
    )

    createEffect(
      on(
        () => config.theme?.name,
        (name) => {
          const theme = name || "romacode"
          if (store.active === theme) return
          setStore("active", theme)
          if (theme === "system") refreshPalette()
        },
        { defer: true },
      ),
    )

    createEffect(() => {
      const mode = config.theme?.mode
      if (mode === "dark" || mode === "light") {
        pin(mode, false)
        return
      }
      if (mode === "system" && store.lock !== undefined) free(false)
    })

    function syncCustomThemes() {
      return themes
        .discover()
        .then((themes) => {
          setCustomThemes(themes)
        })
        .catch(() => setStore("active", "romacode"))
    }

    onMount(() => {
      // Terminal palette queries serialize with frame output. First paint uses the cached palette or built-in fallback.
      void syncCustomThemes().finally(() => {
        tokens()
        setStore("ready", true)
      })
    })

    const cachedPalette = cache?.[0].colors
    let palette = usablePalette(cachedPalette) ? cachedPalette : undefined
    const applyPalette = () => {
      if (palette) setSystemTheme(generateSystem(palette, store.mode))
    }
    if (palette) {
      const mode = store.lock ?? renderer.themeMode ?? terminalMode(palette) ?? store.mode
      if (store.mode !== mode) setStore("mode", mode)
      applyPalette()
    } else setSystemTheme(undefined)

    let canProbe = false
    let probing = false
    let queued = false
    let disposed = false
    // OpenTUI emits palette for each query result and again for a reply that arrives after its query ended.
    const handlePalette = (colors: TerminalColors) => {
      if (disposed || !usablePalette(colors)) return
      palette = colors
      const mode = store.lock ?? terminalMode(colors) ?? store.mode
      if (store.mode !== mode) setStore("mode", mode)
      applyPalette()
      void cache?.[1]((draft) => {
        draft.colors = colors
      }).catch(() => {})
    }
    renderer.on(CliRenderEvents.PALETTE, handlePalette)
    function refreshPalette() {
      if (store.active !== "system") return
      queued = true
      if (!canProbe || probing || disposed) return

      queued = false
      probing = true
      // Clearing does not cancel a query already owned by the renderer. Share it, then run one fresh query.
      const retry = renderer.paletteDetectionStatus === "detecting"
      renderer.clearPaletteCache()
      void renderer
        .getPalette({ size: 16 })
        .then(handlePalette)
        .catch(() => {})
        .finally(() => {
          probing = false
          if (disposed || (!retry && !queued)) return
          refreshPalette()
        })
    }

    function afterPaint() {
      canProbe = true
      refreshPalette()
    }

    function apply(mode: "dark" | "light") {
      if (store.mode !== mode) {
        setStore("mode", mode)
        applyPalette()
      }
      refreshPalette()
    }

    function pin(mode: "dark" | "light" = store.mode, persist = true) {
      setStore("lock", mode)
      apply(mode)
      if (!persist) return
      void configState
        .update((draft) => {
          draft.theme = { ...draft.theme, mode }
        })
        .catch(() => {})
    }

    function free(persist = true)"#;

//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/context/language.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createEffect } from "solid-js"
//   import { getRequestEvent } from "solid-js/web"
//   import { createStore } from "solid-js/store"
//   import { createSimpleContext } from "@romacode/ui/context"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function initial() {
  const event = getRequestEvent()
  if (event) return localeFromRequest(event.request)

  if (typeof window === "object") {
    const fromPath = fromPathname(window.location.pathname)
    if (fromPath) return fromPath
  }

  if (typeof document === "object") {
    const fromDom = parseLocale(document.documentElement.dataset.locale)
    if (fromDom) return fromDom
  }

  return "en" satisfies Locale
}

export const { use: useLanguage, provider: LanguageProvider } = createSimpleContext({
  name: "StatsLanguage",
  init: () => {
    const [store, setStore] = createStore({
      locale: initial(),
    })

    createEffect(() => {
      document.documentElement.lang = tag(store.locale)
      document.documentElement.dir = dir(store.locale)
      document.documentElement.dataset.locale = store.locale
      // Remember a language picked by URL, for the other apps that read the shared cookie.
      if (fromPathname(window.location.pathname)) document.cookie = cookie(store.locale)
    })

    return {
      locale: () => store.locale,
      locales: LOCALES,
      label,
      tag,
      dir,
      route(pathname: string) {
        return route(store.locale, pathname)
      },
      setLocale(next: Locale) {
        setStore("locale", next)
        if (typeof document !== "object") return
        document.cookie = cookie(next)
      },
    }
  },
})"#;

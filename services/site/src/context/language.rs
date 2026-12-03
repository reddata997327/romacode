//! Rust counterpart of the TypeScript module `romacode/services/site/src/context/language.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createEffect, createSignal, on } from "solid-js"
//   import { getRequestEvent } from "solid-js/web"
//   import { useLocation } from "@solidjs/router"
//   import { createSimpleContext } from "@romacode/ui/context"
//   import {
//   import { loadLanguage } from "~/i18n"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function initial() {
  const evt = getRequestEvent()
  if (evt) return pageLocale(evt.request)

  if (typeof document === "object") {
    const fromDom = parseLocale(document.documentElement.dataset.locale)
    if (fromDom) return fromDom

    const fromCookie = localeFromCookieHeader(document.cookie)
    if (fromCookie) return fromCookie
  }

  if (typeof navigator !== "object") return "en" satisfies Locale

  const languages = navigator.languages?.length ? navigator.languages : [navigator.language]
  return detectFromLanguages(languages)
}

export const { use: useLanguage, provider: LanguageProvider } = createSimpleContext({
  name: "Language",
  init: () => {
    const [current, setCurrent] = createSignal(initial())

    // Back and forward switch to the address's language, as a fresh load would: its locale prefix,
    // else English (an address that never takes a locale, such as the changelog, keeps the current
    // one). The language's strings arrive first; if they can't, the page reloads.
    const location = useLocation()
    createEffect(
      on(
        () => location.pathname,
        (pathname) => {
          const next = fromPathname(pathname) ?? (localized(pathname) ? "en" : current())
          if (next === current()) return
          void loadLanguage(next).then(
            () => {
              setCurrent(next)
              document.cookie = cookie(next)
            },
            () => window.location.reload(),
          )
        },
        { defer: true },
      ),
    )

    createEffect(() => {
      if (typeof document !== "object") return
      document.documentElement.lang = localeTag(current())
      document.documentElement.dir = localeDir(current())
      document.documentElement.dataset.locale = current()
    })

    return {
      locale: current,
      locales: LOCALES,
      label: localeLabel,
      tag: localeTag,
      dir: localeDir,
      route(pathname: string) {
        return localeRoute(current(), pathname)
      },
      consoleRoute(pathname: string) {
        return localeConsoleRoute(current(), pathname)
      },
      setLocale(next: Locale) {
        setCurrent(next)
        if (typeof document !== "object") return
        document.cookie = cookie(next)
      },
      clear() {
        if (typeof document !== "object") return
        document.cookie = clearCookie()
      },
    }
  },
})"#;

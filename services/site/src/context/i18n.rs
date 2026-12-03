//! Rust counterpart of the TypeScript module `romacode/services/site/src/context/i18n.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ParentProps } from "solid-js"
//   import { interpolate, lookup, translated, type Key } from "~/i18n"
//   import { useLanguage } from "~/context/language"
//   import { I18nContext } from "~/context/i18n-context"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn I18nProvider(_props: ParentProps) {
    // const language = useLanguage()
    //   const value = {
    //     t(key: Key, params?: Record<string, string | number>) {
    //       return interpolate(lookup(language.locale(), key), params)
    //     },
    //     translated(key: Key) {
    //       return translated(language.locale(), key)
    //     },
    //   }
    //   return <I18nContext.Provider value={value}>{props.children}</I18nContext.Provider>
}
